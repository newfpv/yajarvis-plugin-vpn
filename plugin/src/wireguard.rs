//! One WireGuard or AmneziaWG client profile, isolated from the station's network interfaces and resolver.
use serde_json::{Value, json};
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr};
use std::time::Duration;
use tokio::{
    net::TcpListener,
    task::{JoinHandle, JoinSet},
    time::timeout,
};
use wgproxyrs::{
    config::{Config, ConfigError, resolve_mtu},
    proxy::{ProxyAuth, ProxyCtx, handle_socks5},
    stack::{EngineConfig, EngineHandle, PeerTunnel, spawn_engine},
    tunnel::{UdpTransport, WgTunnel},
};
use zeroize::Zeroizing;

pub fn profile(params: &Value) -> Option<&str> {
    let raw = params
        .get("link")?
        .as_str()?
        .trim()
        .trim_start_matches('\u{feff}');
    raw.lines()
        .find(|line| {
            let line = line.trim();
            !line.is_empty() && !line.starts_with(['#', ';'])
        })?
        .trim()
        .eq_ignore_ascii_case("[Interface]")
        .then_some(raw)
}

fn parse(raw: &str) -> Result<Config, String> {
    if raw.len() > 32 * 1024 {
        return Err("Конфигурация WireGuard больше 32 КиБ.".into());
    }
    // Never echo a parser error. The offending line can contain a private key.
    let cfg = Config::parse(raw).map_err(|e| match e {
        ConfigError::Amnezia => {
            "Проверьте параметры AmneziaWG (Jc, S1–S4, H1–H4, I1–I5) или выгрузите файл .conf заново."
        }
        _ => "Проверьте Address, ключи, Endpoint и AllowedIPs в файле WireGuard.",
    })?;
    if cfg.peers.len() != 1 {
        return Err("Нужен клиентский файл WireGuard с одним [Peer].".into());
    }
    let peer = &cfg.peers[0];
    if cfg.interface.private_key == [0; 32] || peer.public_key == [0; 32] {
        return Err("Пустой ключ WireGuard.".into());
    }
    if cfg.interface.dns.is_empty()
        || cfg.interface.dns.len() > 3
        || !cfg.interface.dns.iter().all(|ip| {
            peer.allowed_ips.iter().any(|net| net.contains(*ip))
                && cfg
                    .interface
                    .addresses
                    .iter()
                    .any(|a| a.addr.is_ipv4() == ip.is_ipv4())
        })
    {
        return Err(
            "Укажите в [Interface] от 1 до 3 адресов DNS, доступных через AllowedIPs.".into(),
        );
    }
    if cfg.interface.addresses.len() > 2
        || cfg
            .interface
            .addresses
            .iter()
            .any(|a| a.addr.is_unspecified() || a.addr.is_multicast())
    {
        return Err("Проверьте адреса интерфейса WireGuard.".into());
    }
    Ok(cfg)
}

fn name(cfg: &Config) -> &'static str {
    if cfg.interface.is_amnezia() {
        "AmneziaWG"
    } else {
        "WireGuard"
    }
}

// The panel recognizes a profile by security == "WireGuard"; AmneziaWG differs only in the name.
pub fn validate(raw: &str) -> Result<Value, String> {
    let cfg = parse(raw)?;
    Ok(json!({"name":name(&cfg),"network":"udp","security":"WireGuard"}))
}

fn credential() -> Result<String, String> {
    let mut bytes = [0u8; 20];
    getrandom::fill(&mut bytes).map_err(|_| "Не удалось создать пароль локального туннеля.")?;
    Ok(bytes.iter().map(|b| format!("{b:02x}")).collect())
}

pub struct Tunnel {
    raw: Zeroizing<String>,
    name: &'static str,
    engine: EngineHandle,
    listener: JoinHandle<()>,
    addr: SocketAddr,
    user: String,
    pass: Zeroizing<String>,
}

impl Drop for Tunnel {
    fn drop(&mut self) {
        self.listener.abort();
        self.engine.stop();
    }
}

impl Tunnel {
    pub fn matches(&self, raw: &str) -> bool {
        self.raw.as_str() == raw && !self.listener.is_finished()
    }

    pub fn snapshot(&self) -> Value {
        json!({
            "socks": self.addr.to_string(), "user": self.user, "pass": self.pass.as_str(), "udp": true,
            "info": {"name":self.name,"network":"udp","security":"WireGuard","handshake":self.engine.is_up()}
        })
    }

    pub async fn open(raw: &str) -> Result<Self, String> {
        let mut cfg = parse(raw)?;
        let name = name(&cfg);
        let peer = cfg.peers.remove(0);
        let endpoint = timeout(
            Duration::from_secs(3),
            tokio::net::lookup_host(&peer.endpoint),
        )
        .await
        .map_err(|_| "Долго нет ответа DNS для Endpoint.")?
        .map_err(|_| "Не удалось найти сервер WireGuard.")?
        .find(|a| a.port() != 0 && !a.ip().is_unspecified() && !a.ip().is_multicast())
        .ok_or("Недопустимый Endpoint WireGuard.")?;
        let any = if endpoint.is_ipv4() {
            IpAddr::V4(Ipv4Addr::UNSPECIFIED)
        } else {
            IpAddr::V6(Ipv6Addr::UNSPECIFIED)
        };
        let transport = UdpTransport::new(
            SocketAddr::new(any, cfg.interface.listen_port.unwrap_or(0)),
            endpoint,
        )
        .map_err(|_| "Не удалось открыть UDP для WireGuard. Проверьте ListenPort.")?;
        let server = TcpListener::bind((Ipv4Addr::LOCALHOST, 0))
            .await
            .map_err(|_| "Не удалось открыть локальный SOCKS5.")?;
        let addr = server
            .local_addr()
            .map_err(|_| "Не удалось определить порт SOCKS5.")?;
        let user = credential()?;
        let pass = Zeroizing::new(credential()?);
        let tunnel = WgTunnel::with_amnezia(
            cfg.interface.private_key,
            peer.public_key,
            peer.preshared_key,
            peer.persistent_keepalive,
            cfg.interface.amnezia,
            Box::new(transport),
        )
        .map_err(|_| "Недопустимые параметры AmneziaWG.")?;
        let (engine, _) = spawn_engine(
            vec![PeerTunnel {
                tunnel,
                allowed_ips: peer.allowed_ips,
                endpoint: peer.endpoint,
            }],
            EngineConfig {
                addresses: cfg.interface.addresses,
                dns_servers: cfg.interface.dns,
                mtu: resolve_mtu(None, cfg.interface.mtu) as usize,
            },
        );
        let ctx = ProxyCtx::new(engine.clone()).with_auth(Some(ProxyAuth {
            user: user.clone(),
            pass: pass.to_string(),
        }));
        let listener = tokio::spawn(async move {
            let mut active = JoinSet::new();
            loop {
                tokio::select! {
                    _ = active.join_next(), if !active.is_empty() => {}
                    incoming = server.accept(), if active.len() < 48 => {
                        let Ok((stream, _)) = incoming else { break };
                        active.spawn(handle_socks5(stream, ctx.clone()));
                    }
                }
            }
        });
        Ok(Self {
            raw: Zeroizing::new(raw.into()),
            name,
            engine,
            listener,
            addr,
            user,
            pass,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    use wgproxyrs::keys::{KeyPair, generate_keypair};

    fn config(local: &KeyPair, remote: &KeyPair, port: u16, other: u16) -> String {
        format!(
            "# test\n[Interface]\nPrivateKey = {}\nAddress = 10.77.0.2/32\nDNS = 10.77.0.1\nListenPort = {port}\n[Peer]\nPublicKey = {}\nEndpoint = 127.0.0.1:{other}\nAllowedIPs = 0.0.0.0/0\nPersistentKeepalive = 25",
            local.private_key_b64, remote.public_key_b64
        )
    }

    #[test]
    fn rejects_bad_profiles_without_disclosing_keys() {
        assert!(profile(&json!({"link":"socks5://example.org:8080"})).is_none());
        let bad = "[Interface]\nPrivateKey = never-print-this\n";
        assert!(!validate(bad).unwrap_err().contains("never-print-this"));
        let raw = config(&generate_keypair(), &generate_keypair(), 0, 12345);
        assert!(validate(&raw.replace("DNS = 10.77.0.1", "")).is_err());
        assert!(validate(&raw.replace("0.0.0.0/0", "10.55.0.0/16")).is_err());
        assert!(validate(&raw).is_ok());
    }

    const AWG: &str = "Jc = 4\nJmin = 40\nJmax = 70\nS1 = 20\nS2 = 30\nS3 = 16\nS4 = 12\nH1 = 100-200\nH2 = 300-400\nH3 = 500-600\nH4 = 700-800\nI1 = <b 0xc000000001><r 64>\nI2 =\nHeaderProtectionKey = AAECAwQFBgcICQoLDA0ODxAREhMUFRYXGBkaGxwdHh8=\nContentPaddingAddition = 0-64\nRandomTrailers = on\n[Peer]";

    #[test]
    fn recognizes_amnezia_and_rejects_bad_parameters() {
        let raw = config(&generate_keypair(), &generate_keypair(), 0, 12345);
        assert_eq!(validate(&raw).unwrap()["name"], "WireGuard");
        let awg = raw.replace("[Peer]", AWG);
        let view = validate(&awg).unwrap();
        assert_eq!(view["name"], "AmneziaWG");
        assert_eq!(view["security"], "WireGuard");
        assert!(validate(&awg.replace("Keepalive = 25", "Keepalive = 20-30")).is_ok());
        for bad in [
            awg.replace("H2 = 300-400", "H2 = 150"), // overlaps H1
            awg.replace("S1 = 20", "S1 = 4"),        // too short for header protection
            awg.replace("Jc = 4", "Jc = many"),
            awg.replace("I2 =", "J1 = <r 8>"), // AmneziaWG 1.5
        ] {
            assert!(validate(&bad).unwrap_err().contains("AmneziaWG"));
        }
    }

    #[tokio::test]
    async fn local_peers_handshake_and_require_socks_auth() {
        local_peers(|raw| raw).await;
    }

    #[tokio::test]
    async fn local_amnezia_peers_handshake() {
        local_peers(|raw| raw.replace("[Peer]", AWG)).await;
    }

    async fn local_peers(profile: fn(String) -> String) {
        let a = generate_keypair();
        let b = generate_keypair();
        let sock = || std::net::UdpSocket::bind("127.0.0.1:0").unwrap();
        let (sa, sb) = (sock(), sock());
        let (pa, pb) = (
            sa.local_addr().unwrap().port(),
            sb.local_addr().unwrap().port(),
        );
        let raw = profile(config(&a, &b, pa, pb));
        drop((sa, sb));
        let first = Tunnel::open(&raw).await.unwrap();
        let second =
            Tunnel::open(&profile(config(&b, &a, pb, pa)).replace("10.77.0.2", "10.77.0.1"))
                .await
                .unwrap();
        assert!(first.matches(&raw));
        assert!(first.addr.ip().is_loopback());
        assert!(!first.snapshot().to_string().contains(&a.private_key_b64));
        let mut s = tokio::net::TcpStream::connect(first.addr).await.unwrap();
        s.write_all(&[5, 1, 0]).await.unwrap();
        let mut resp = [0; 2];
        s.read_exact(&mut resp).await.unwrap();
        assert_eq!(resp, [5, 255]);
        timeout(Duration::from_secs(12), async {
            while !first.engine.is_up() || !second.engine.is_up() {
                tokio::time::sleep(Duration::from_millis(50)).await;
            }
        })
        .await
        .expect("local handshake");

        // A live peer alone is insufficient for a voice client. Check the
        // authenticated UDP ASSOCIATE exchange and the local relay address.
        timeout(Duration::from_secs(3), async {
            let mut s = tokio::net::TcpStream::connect(first.addr).await.unwrap();
            s.write_all(&[5, 1, 2]).await.unwrap();
            s.read_exact(&mut resp).await.unwrap();
            assert_eq!(resp, [5, 2]);
            let mut auth = vec![1, first.user.len() as u8];
            auth.extend_from_slice(first.user.as_bytes());
            auth.push(first.pass.len() as u8);
            auth.extend_from_slice(first.pass.as_bytes());
            s.write_all(&auth).await.unwrap();
            s.read_exact(&mut resp).await.unwrap();
            assert_eq!(resp, [1, 0]);
            s.write_all(&[5, 3, 0, 1, 0, 0, 0, 0, 0, 0]).await.unwrap();
            let mut reply = [0; 10];
            s.read_exact(&mut reply).await.unwrap();
            assert_eq!(reply[..8], [5, 0, 0, 1, 127, 0, 0, 1]);
            assert_ne!(reply[8..], [0, 0]);
        })
        .await
        .expect("local UDP associate");
    }
}
