//! What passes between the window and the helper.
//!
//! A request is one byte out of a fixed list, so there is nothing to inject and no parser to
//! attack. The helper stops talking to a window that sends anything else.

use std::io::{self, Read, Write};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Request {
    ReadState,
    SetModernRepaya(bool),
    SetStartup(bool),
    SetShortcut(bool),
    OpenGuide,
    AddKeyboard,
}

impl Request {
    const ALL: [Self; 9] = [
        Self::ReadState,
        Self::SetModernRepaya(false),
        Self::SetModernRepaya(true),
        Self::SetStartup(false),
        Self::SetStartup(true),
        Self::SetShortcut(false),
        Self::SetShortcut(true),
        Self::OpenGuide,
        Self::AddKeyboard,
    ];

    pub fn send(self, mut to: impl Write) -> io::Result<()> {
        let code = Self::ALL.iter().position(|&request| request == self);
        to.write_all(&[code.map_or(u8::MAX, |code| code as u8)])
    }

    /// `None` at the end of the stream, i.e. when the window has closed.
    pub fn receive(mut from: impl Read) -> io::Result<Option<Self>> {
        let mut code = [0];
        match from.read_exact(&mut code) {
            Ok(()) => {}
            Err(error)
                if matches!(
                    error.kind(),
                    io::ErrorKind::UnexpectedEof | io::ErrorKind::BrokenPipe
                ) =>
            {
                return Ok(None);
            }
            Err(error) => return Err(error),
        }
        match Self::ALL.get(usize::from(code[0])) {
            Some(&request) => Ok(Some(request)),
            None => Err(io::ErrorKind::InvalidData.into()),
        }
    }
}

/// How things stand. `None` where that could not be determined.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct State {
    pub modern_repaya: Option<bool>,
    pub startup: Option<bool>,
    pub shortcut: Option<bool>,
    /// Whether it is registered on this computer, and whether the user has it under Win+Space.
    pub keyboard_installed: Option<bool>,
    pub keyboard_added: Option<bool>,
}

/// Always carries the state after the request, whether it worked or not, so that the window
/// shows what is and not what it hoped for.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Reply {
    pub state: State,
    pub error: Option<String>,
}

/// Far longer than any message there is.
const MAX_MESSAGE: usize = 4096;
/// A byte for each part of the state, and two for the length of the message.
const HEADER: usize = 7;

impl Reply {
    pub fn send(&self, mut to: impl Write) -> io::Result<()> {
        let State {
            modern_repaya,
            startup,
            shortcut,
            keyboard_installed,
            keyboard_added,
        } = self.state;
        let message = self.error.as_deref().unwrap_or_default();
        let message = &message[..message.floor_char_boundary(MAX_MESSAGE)];

        let mut bytes = Vec::with_capacity(HEADER + message.len());
        for field in [
            modern_repaya,
            startup,
            shortcut,
            keyboard_installed,
            keyboard_added,
        ] {
            bytes.push(field.map_or(2, u8::from));
        }
        bytes.extend((message.len() as u16).to_le_bytes());
        bytes.extend(message.as_bytes());
        to.write_all(&bytes)
    }

    pub fn receive(mut from: impl Read) -> io::Result<Self> {
        let mut header = [0; HEADER];
        from.read_exact(&mut header)?;
        let [
            modern_repaya,
            startup,
            shortcut,
            keyboard_installed,
            keyboard_added,
            low,
            high,
        ] = header;
        let field = |byte| match byte {
            0 => Ok(Some(false)),
            1 => Ok(Some(true)),
            2 => Ok(None),
            _ => Err(io::Error::from(io::ErrorKind::InvalidData)),
        };
        let len = usize::from(u16::from_le_bytes([low, high]));
        if len > MAX_MESSAGE {
            return Err(io::ErrorKind::InvalidData.into());
        }
        let mut message = vec![0; len];
        from.read_exact(&mut message)?;
        let message = String::from_utf8(message).map_err(|_| io::ErrorKind::InvalidData)?;
        Ok(Self {
            state: State {
                modern_repaya: field(modern_repaya)?,
                startup: field(startup)?,
                shortcut: field(shortcut)?,
                keyboard_installed: field(keyboard_installed)?,
                keyboard_added: field(keyboard_added)?,
            },
            error: (!message.is_empty()).then_some(message),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn requests_survive_the_trip() {
        for request in Request::ALL {
            let mut bytes = Vec::new();
            request.send(&mut bytes).unwrap();
            assert_eq!(bytes.len(), 1);
            assert_eq!(Request::receive(&*bytes).unwrap(), Some(request));
        }
        assert_eq!(Request::receive(&[][..]).unwrap(), None);
    }

    #[test]
    fn anything_else_is_refused() {
        for byte in Request::ALL.len() as u8..=u8::MAX {
            assert!(Request::receive(&[byte][..]).is_err(), "{byte}");
        }
    }

    #[test]
    fn replies_survive_the_trip() {
        let state = State {
            modern_repaya: Some(true),
            startup: Some(false),
            shortcut: None,
            keyboard_installed: Some(true),
            keyboard_added: Some(false),
        };
        for error in [None, Some("අවසර නැත".to_owned())] {
            let reply = Reply { state, error };
            let mut bytes = Vec::new();
            reply.send(&mut bytes).unwrap();
            assert_eq!(Reply::receive(&*bytes).unwrap(), reply);
        }
    }

    #[test]
    fn broken_replies_are_errors_and_not_panics() {
        let broken: [&[u8]; 6] = [
            &[],
            &[0, 0, 0],
            &[9, 0, 0, 0, 0, 0, 0],
            &[0, 0, 0, 0, 0, 5, 0, b'a'],
            &[0, 0, 0, 0, 0, 255, 255],
            &[0, 0, 0, 0, 0, 1, 0, 0xFF],
        ];
        for bytes in broken {
            assert!(Reply::receive(bytes).is_err(), "{bytes:?}");
        }
    }

    #[test]
    fn long_messages_are_cut_between_characters() {
        let reply = Reply {
            state: State::default(),
            error: Some("ක".repeat(MAX_MESSAGE)),
        };
        let mut bytes = Vec::new();
        reply.send(&mut bytes).unwrap();
        let message = Reply::receive(&*bytes).unwrap().error.unwrap();
        assert!(message.len() <= MAX_MESSAGE && message.chars().all(|c| c == 'ක'));
    }
}
