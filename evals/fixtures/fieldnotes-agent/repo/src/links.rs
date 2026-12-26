use crate::ids;

const MAX_TITLE: usize = 80;

#[derive(Debug, PartialEq)]
pub enum Link {
    Show(String),
    New(String),
}

/// Parses a link the system handed to the app.
pub fn parse(url: &str) -> Option<Link> {
    let rest = url.strip_prefix("fieldnotes://")?;
    if let Some(id) = rest.strip_prefix("note/") {
        return ids::is_id(id).then(|| Link::Show(id.to_string()));
    }
    let query = rest.strip_prefix("new?")?;
    let raw = query.split('&').find_map(|pair| pair.strip_prefix("title="))?;
    let mut title = decode(raw)?.replace(|c: char| c.is_control(), " ");
    title.truncate(MAX_TITLE);
    Some(Link::New(title))
}

fn decode(text: &str) -> Option<String> {
    let mut out = Vec::with_capacity(text.len());
    let mut bytes = text.bytes();
    while let Some(byte) = bytes.next() {
        if byte == b'%' {
            let high = char::from(bytes.next()?).to_digit(16)?;
            let low = char::from(bytes.next()?).to_digit(16)?;
            out.push(u8::try_from(high * 16 + low).unwrap());
        } else {
            out.push(byte);
        }
    }
    String::from_utf8(out).ok()
}
