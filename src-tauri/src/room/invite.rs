//! Invitations: `https://<server>/r/<code>#<secret>`, the same as `candyplay://join/…`, or 16 characters by hand.
use super::seal::ALPHABET;

#[derive(Clone, Debug, PartialEq)]
pub struct Invite {
    /// Name and, if it has one, port.
    pub server: String,
    pub code: String,
    pub secret: String,
}
impl Invite {
    /// `server` is where a code written by hand belongs.
    pub fn read(text: &str, server: Option<&str>) -> Option<Self> {
        let text = text.trim();
        if text.len() > 300 {
            return None;
        }
        let rest = ["https://", "http://"]
            .iter()
            .find_map(|scheme| after(text, scheme))
            .map(|rest| (rest, "/r/"))
            .or_else(|| after(text, "candyplay://join/").map(|rest| (rest, "/")));
        if let Some((rest, path)) = rest {
            let (server, rest) = rest.split_once(path)?;
            let (code, secret) = rest.split_once('#')?;
            // Some programs add a slash or more parameters to the addresses they show.
            let code = code.split(['?', '/']).next()?;
            return Some(Self {
                server: host(server)?,
                code: letters(code)?,
                secret: letters(secret)?,
            });
        }
        let all: String = text
            .chars()
            .filter(|c| !c.is_whitespace() && *c != '-')
            .collect();
        let (code, secret) = all.is_ascii().then(|| all.split_at_checked(8))??;
        Some(Self {
            server: host(server?)?,
            code: letters(code)?,
            secret: letters(secret)?,
        })
    }
    pub fn link(&self) -> String {
        let scheme = if local(&self.server) { "http" } else { "https" };
        format!("{scheme}://{}/r/{}#{}", self.server, self.code, self.secret)
    }
    /// To read aloud: `ABCD-EFGH-JKMN-PQRS`.
    pub fn typed(&self) -> String {
        let (code, secret) = (&self.code, &self.secret);
        [&code[..4], &code[4..], &secret[..4], &secret[4..]].join("-")
    }
    /// What people pass to each other. It only names the server if it isn't the usual one.
    pub fn shared(&self, usual: Option<&str>) -> String {
        if usual == Some(self.server.as_str()) {
            self.typed()
        } else {
            format!("{}@{}", self.typed(), self.server)
        }
    }
    pub fn socket(&self) -> String {
        socket(&self.server)
    }
}
fn after<'a>(text: &'a str, start: &str) -> Option<&'a str> {
    let head = text.get(..start.len())?;
    head.eq_ignore_ascii_case(start)
        .then(|| &text[start.len()..])
}
/// A code or a secret, in capitals.
pub fn letters(text: &str) -> Option<String> {
    let text = text.to_ascii_uppercase();
    (text.len() == 8 && text.bytes().all(|b| ALPHABET.contains(&b))).then_some(text)
}
/// Only a name and a port: nothing that could turn it into another address.
pub fn host(text: &str) -> Option<String> {
    let text = text.trim().to_ascii_lowercase();
    let (name, port) = text.split_once(':').unwrap_or((&text, "443"));
    let valid = !name.is_empty()
        && name.len() <= 253
        && name.split('.').all(|part| {
            !part.is_empty()
                && !part.starts_with('-')
                && part.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')
        })
        && port.parse::<u16>().is_ok_and(|p| p > 0);
    valid.then_some(text)
}
/// A server on this computer, to try things out. Everything else goes encrypted.
fn local(server: &str) -> bool {
    matches!(server.split(':').next(), Some("127.0.0.1" | "localhost"))
}
pub fn socket(server: &str) -> String {
    let scheme = if local(server) { "ws" } else { "wss" };
    format!("{scheme}://{server}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_invitation_reads_the_same_however_it_arrives() {
        let invite = Invite {
            server: "rooms.example.org".into(),
            code: "K7MXQ2PA".into(),
            secret: "WERTYU23".into(),
        };
        let server = Some("rooms.example.org");
        for text in [
            "https://rooms.example.org/r/K7MXQ2PA#WERTYU23",
            " HTTPS://Rooms.Example.org/r/k7mxq2pa/?utm=x#wertyu23 ",
            "candyplay://join/rooms.example.org/K7MXQ2PA#WERTYU23",
            "candyplay://join/rooms.example.org/K7MXQ2PA/#WERTYU23",
            "k7mx-q2pa-wert-yu23",
            "K7MX Q2PA WERT YU23",
            &invite.link(),
            &invite.typed(),
        ] {
            assert_eq!(Invite::read(text, server).as_ref(), Some(&invite), "{text}");
        }
        assert_eq!(invite.typed(), "K7MX-Q2PA-WERT-YU23");
        assert_eq!(invite.shared(server), "K7MX-Q2PA-WERT-YU23");
        for usual in [None, Some("other.example.org")] {
            assert_eq!(
                invite.shared(usual),
                "K7MX-Q2PA-WERT-YU23@rooms.example.org"
            );
        }
        assert_eq!(Invite::read(&invite.typed(), None), None);
        assert_eq!(invite.socket(), "wss://rooms.example.org");
        assert_eq!(socket("127.0.0.1:8787"), "ws://127.0.0.1:8787");
        // Only a real loopback address may go without encryption.
        assert_eq!(
            socket("127.0.0.1.example.org"),
            "wss://127.0.0.1.example.org"
        );
    }

    #[test]
    fn nothing_else_gets_through() {
        let server = Some("rooms.example.org");
        for text in [
            "",
            "K7MX-Q2PA",
            "K7MX-Q2PA-WERT-YU230",
            "K7MX-Q2PA-WERT-YU2O",
            "ñ7MXQ2PAWERTYU2",
            "https://rooms.example.org/r/K7MXQ2PA",
            "https://rooms.example.org/r/#WERTYU23",
            "https://user@rooms.example.org/r/K7MXQ2PA#WERTYU23",
            "https://a b/r/K7MXQ2PA#WERTYU23",
            "https://rooms.example.org:99999/r/K7MXQ2PA#WERTYU23",
            "https:///r/K7MXQ2PA#WERTYU23",
            "candyplay://join/\\\\server\\share/K7MXQ2PA#WERTYU23",
            "file://rooms.example.org/r/K7MXQ2PA#WERTYU23",
        ] {
            assert_eq!(Invite::read(text, server), None, "{text}");
        }
    }
}
