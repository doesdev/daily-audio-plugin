//! The VST3 format's own preset file: a state as the host was given
//! it, whose it is, and a few words about it. Forty-eight bytes that
//! say where the list of chunks is, the chunks, and the list.

use kit::Info;

pub const EXTENSION: &str = "vstpreset";
const MAGIC: &[u8; 4] = b"VST3";
const LIST: &[u8; 4] = b"List";
const STATE: &[u8; 4] = b"Comp";
const ABOUT: &[u8; 4] = b"Info";
const HEADER: usize = 48;
const ENTRY: usize = 20;
// As many chunks as the format's own reader takes.
const MOST: usize = 128;

/// What a file holds.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Preset {
    /// Whose it is: the processor's class, as the format spells it.
    pub class: String,
    pub state: Vec<u8>,
    /// Words about it, by name, in order.
    pub about: Vec<(String, String)>,
}

impl Preset {
    pub fn about(&self, name: &str) -> Option<&str> {
        let found = self.about.iter().find(|(id, _)| id == name);
        found.map(|(_, value)| value.as_str())
    }
}

/// A plugin's class as a preset names it.
pub fn class(info: &Info) -> String {
    let [a, b, c, d] = info.vst3_processor;
    format!("{a:08X}{b:08X}{c:08X}{d:08X}")
}

fn escaped(text: &str) -> String {
    text.chars()
        .filter(|c| !c.is_control())
        .map(|c| match c {
            '&' => "&amp;".into(),
            '<' => "&lt;".into(),
            '>' => "&gt;".into(),
            '"' => "&quot;".into(),
            c => c.to_string(),
        })
        .collect()
}

fn plain(text: &str) -> String {
    [
        ("&lt;", "<"),
        ("&gt;", ">"),
        ("&quot;", "\""),
        ("&apos;", "'"),
        ("&amp;", "&"),
    ]
    .iter()
    .fold(text.to_string(), |text, (from, to)| text.replace(from, to))
}

fn written(about: &[(String, String)]) -> String {
    let rows: String = about
        .iter()
        .map(|(id, value)| {
            let (id, value) = (escaped(id), escaped(value));
            format!("\t<Attribute id=\"{id}\" value=\"{value}\" type=\"string\" flags=\"\"/>\r\n")
        })
        .collect();
    format!("<?xml version=\"1.0\" encoding=\"utf-8\"?>\r\n<MetaInfo>\r\n{rows}</MetaInfo>\r\n")
}

// The rows of a list of attributes. Not a reader of XML: the file is
// written by hosts and by us in one flat form, and what is not in that
// form is passed over.
fn read_about(xml: &str) -> Vec<(String, String)> {
    let value = |row: &str, name: &str| {
        let from = row.find(&format!("{name}=\""))? + name.len() + 2;
        let rest = &row[from..];
        Some(plain(&rest[..rest.find('"')?]))
    };
    xml.split("<Attribute ")
        .skip(1)
        .filter_map(|row| Some((value(row, "id")?, value(row, "value")?)))
        .collect()
}

pub fn encode(preset: &Preset) -> Vec<u8> {
    let about = written(&preset.about).into_bytes();
    let chunks: [(&[u8; 4], &[u8]); 2] = [(STATE, &preset.state), (ABOUT, &about)];
    let mut out = MAGIC.to_vec();
    out.extend_from_slice(&1i32.to_le_bytes());
    out.extend(format!("{:0<32.32}", preset.class).bytes());
    let end = HEADER + chunks.iter().map(|(_, bytes)| bytes.len()).sum::<usize>();
    out.extend_from_slice(&(end as i64).to_le_bytes());
    let mut list = LIST.to_vec();
    list.extend_from_slice(&(chunks.len() as i32).to_le_bytes());
    for (id, bytes) in chunks {
        list.extend_from_slice(id);
        list.extend_from_slice(&(out.len() as i64).to_le_bytes());
        list.extend_from_slice(&(bytes.len() as i64).to_le_bytes());
        out.extend_from_slice(bytes);
    }
    out.extend(list);
    out
}

/// What `bytes` hold, or `None` for what is not such a file or has no
/// state in it. Nothing it says of itself is trusted: a length that
/// runs off the end is a file cut short.
pub fn decode(bytes: &[u8]) -> Option<Preset> {
    let at = |from: usize| -> Option<usize> {
        let eight = bytes.get(from..from.checked_add(8)?)?;
        usize::try_from(i64::from_le_bytes(eight.try_into().ok()?)).ok()
    };
    (bytes.get(..4)? == MAGIC).then_some(())?;
    let class = std::str::from_utf8(bytes.get(8..40)?).ok()?.to_string();
    let list = at(40)?;
    (bytes.get(list..list.checked_add(4)?)? == LIST).then_some(())?;
    let count = bytes.get(list + 4..list + 8)?;
    let count = u32::from_le_bytes(count.try_into().ok()?) as usize;
    let mut found = Preset {
        class,
        ..Preset::default()
    };
    let mut whole = false;
    for n in 0..count.min(MOST) {
        let entry = list + 8 + n * ENTRY;
        let id = bytes.get(entry..entry + 4)?;
        let (from, long) = (at(entry + 4)?, at(entry + 12)?);
        let chunk = bytes.get(from..from.checked_add(long)?)?;
        if id == STATE {
            found.state = chunk.to_vec();
            whole = true;
        } else if id == ABOUT {
            found.about = read_about(&String::from_utf8_lossy(chunk));
        }
    }
    whole.then_some(found)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn some() -> Preset {
        Preset {
            class: "00000001000000020000000300ABCDEF".into(),
            state: vec![7, 0, 255, 60, 38],
            about: vec![
                ("PlugInName".into(), "Thing".into()),
                ("Song".into(), "Rock & \"Roll\" <live>".into()),
            ],
        }
    }

    #[test]
    fn what_is_written_is_read_back_whole() {
        assert_eq!(decode(&encode(&some())), Some(some()));
    }

    #[test]
    fn a_file_is_laid_out_as_the_format_says() {
        let bytes = encode(&some());
        assert_eq!(&bytes[..4], b"VST3");
        assert_eq!(bytes[4..8], 1i32.to_le_bytes());
        assert_eq!(&bytes[8..40], some().class.as_bytes());
        let list = i64::from_le_bytes(bytes[40..48].try_into().unwrap()) as usize;
        assert_eq!(&bytes[list..list + 4], b"List");
        assert_eq!(bytes[list + 4..list + 8], 2i32.to_le_bytes());
        // The state is first, right after the header.
        assert_eq!(&bytes[list + 8..list + 12], b"Comp");
        assert_eq!(bytes[list + 12..list + 20], 48i64.to_le_bytes());
        assert_eq!(bytes.len(), list + 8 + 2 * 20);
    }

    #[test]
    fn a_file_cut_short_or_spoiled_is_none_and_never_a_crash() {
        let bytes = encode(&some());
        for end in 0..bytes.len() {
            assert_eq!(decode(&bytes[..end]), None, "{end}");
        }
        for at in 0..bytes.len() {
            let mut spoiled = bytes.clone();
            spoiled[at] = 0xFF;
            let _ = decode(&spoiled);
        }
    }
}
