//! The pack: every plugin's library and what to say about it, in one
//! run of bytes the setup carries inside itself.
//!
//! ```text
//! "DAPPACK1"
//! u32, little end first: how long the index is
//! the index, JSON: { made, plugins: [{ id, name, about, version,
//!                                      len, packed, sha256 }] }
//! each plugin's library, deflated, in the index's order
//! the store's library, deflated, if the index has a `store`:
//!   { file, version, len, packed, sha256 }
//! ```
//!
//! The store's library is the one file every plugin loads to keep
//! things in common (`docs/decisions/0010`). A pack without one is
//! still a pack.
//!
//! A plugin's VST3 and its CLAP are the same library under two names,
//! so it is carried once. `scripts/setup.js` writes this; nothing else
//! does.

use serde_json::Value;
use sha2::{Digest, Sha256};

const MAGIC: &[u8; 8] = b"DAPPACK1";

/// One plugin as the pack describes it.
#[derive(Debug, Clone, PartialEq)]
pub struct Carried {
    /// The folder name in the repo: `stillroom`.
    pub id: String,
    /// What a host shows, and what the files are called: `Stillroom`.
    pub name: String,
    /// One line on what it is.
    pub about: String,
    pub version: String,
    len: usize,
    sha256: String,
    // Where its deflated library lies in the pack.
    from: usize,
    packed: usize,
}

fn sum_of(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

impl Carried {
    /// Whether `bytes` are this library as it was released.
    pub fn is(&self, bytes: &[u8]) -> bool {
        bytes.len() == self.len && sum_of(bytes) == self.sha256
    }
}

/// A pack that has been read and found whole.
#[derive(Debug)]
pub struct Pack<'a> {
    bytes: &'a [u8],
    /// The day it was made, as the release wrote it.
    pub made: String,
    pub plugins: Vec<Carried>,
    /// The store's library, if this setup carries one. Its `name` is
    /// the file it is installed as.
    pub store: Option<Carried>,
}

/// What is wrong with a pack, in words for a person.
#[derive(Debug, PartialEq)]
pub struct Broken(pub String);

impl std::fmt::Display for Broken {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

fn broken<T>(why: &str) -> Result<T, Broken> {
    Err(Broken(why.to_string()))
}

impl<'a> Pack<'a> {
    /// Reads a pack's index and checks every library is all there.
    /// Nothing is inflated until it is asked for.
    pub fn read(bytes: &'a [u8]) -> Result<Self, Broken> {
        if bytes.is_empty() {
            return broken("this setup carries no plugins: it is a build, not a release");
        }
        if bytes.len() < 12 || &bytes[..8] != MAGIC {
            return broken("this setup's plugins are not in a form it knows");
        }
        let index_len = u32::from_le_bytes([bytes[8], bytes[9], bytes[10], bytes[11]]) as usize;
        let Some(index) = bytes.get(12..12 + index_len) else {
            return broken("this setup is cut short: download it again");
        };
        let Ok(index) = serde_json::from_slice::<Value>(index) else {
            return broken("this setup's list of plugins cannot be read");
        };
        let text = |v: &Value, key: &str| v[key].as_str().unwrap_or_default().to_string();
        // A name goes into a path: it must be a plain name.
        let plain = |s: &str| {
            !s.is_empty()
                && !s.starts_with('.')
                && !s.ends_with(['.', ' '])
                && s.chars()
                    .all(|c| c.is_ascii_alphanumeric() || " -_.".contains(c))
        };
        let mut from = 12 + index_len;
        // One library as the index describes it, lying next in the
        // pack; its id and name are read by the caller's two keys.
        let mut next = |entry: &Value, id: String, name: String| {
            let packed = entry["packed"].as_u64().unwrap_or(0) as usize;
            let carried = Carried {
                id,
                name,
                about: text(entry, "about"),
                version: text(entry, "version"),
                len: entry["len"].as_u64().unwrap_or(0) as usize,
                sha256: text(entry, "sha256"),
                from,
                packed,
            };
            if !plain(&carried.id) || !plain(&carried.name) || carried.version.is_empty() {
                return broken("this setup's list of plugins has a name it cannot use");
            }
            from += packed;
            match from > bytes.len() {
                true => broken("this setup is cut short: download it again"),
                false => Ok(carried),
            }
        };
        let plugins = index["plugins"]
            .as_array()
            .map(Vec::as_slice)
            .unwrap_or(&[])
            .iter()
            .map(|entry| next(entry, text(entry, "id"), text(entry, "name")))
            .collect::<Result<Vec<_>, _>>()?;
        let store = match &index["store"] {
            entry if entry.is_object() => Some(next(entry, "store".into(), text(entry, "file"))?),
            _ => None,
        };
        Ok(Self {
            bytes,
            made: text(&index, "made"),
            plugins,
            store,
        })
    }

    pub fn find(&self, id: &str) -> Option<&Carried> {
        self.plugins.iter().find(|plugin| plugin.id == id)
    }

    /// A plugin's library, inflated and checked against its sum.
    pub fn library(&self, plugin: &Carried) -> Result<Vec<u8>, Broken> {
        let packed = &self.bytes[plugin.from..plugin.from + plugin.packed];
        let Ok(library) =
            miniz_oxide::inflate::decompress_to_vec_with_limit(packed, plugin.len.max(1))
        else {
            return broken(&format!(
                "{} did not unpack: download the setup again",
                plugin.name
            ));
        };
        if !plugin.is(&library) {
            return broken(&format!(
                "{} is not what was released: download the setup again",
                plugin.name
            ));
        }
        Ok(library)
    }
}

/// A pack of these libraries, for tests: `(id, name, version, library)`.
#[cfg(test)]
pub fn made_of(plugins: &[(&str, &str, &str, &[u8])]) -> Vec<u8> {
    made_with(plugins, None)
}

/// The same with a store's library: `(file, version, library)`.
#[cfg(test)]
pub fn made_with(
    plugins: &[(&str, &str, &str, &[u8])],
    store: Option<(&str, &str, &[u8])>,
) -> Vec<u8> {
    let mut blobs = Vec::new();
    let mut described = |library: &[u8]| {
        let packed = miniz_oxide::deflate::compress_to_vec(library, 6);
        let entry = serde_json::json!({
            "len": library.len(), "packed": packed.len(), "sha256": sum_of(library),
        });
        blobs.extend(packed);
        entry
    };
    let entries: Vec<Value> = plugins
        .iter()
        .map(|(id, name, version, library)| {
            let mut entry = described(library);
            entry["id"] = (*id).into();
            entry["name"] = (*name).into();
            entry["about"] = format!("About {name}.").into();
            entry["version"] = (*version).into();
            entry
        })
        .collect();
    let mut index = serde_json::json!({ "made": "2026-12-03", "plugins": entries });
    if let Some((file, version, library)) = store {
        let mut entry = described(library);
        entry["file"] = file.into();
        entry["version"] = version.into();
        index["store"] = entry;
    }
    let index = index.to_string();
    let mut out = MAGIC.to_vec();
    out.extend((index.len() as u32).to_le_bytes());
    out.extend(index.as_bytes());
    out.extend(blobs);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_pack_gives_back_each_library_as_it_went_in() {
        let (one, two) = (
            vec![7u8; 5000],
            (0..=255u8).cycle().take(9000).collect::<Vec<_>>(),
        );
        let bytes = made_of(&[
            ("stillroom", "Stillroom", "0.1.3", &one),
            ("hand-me-down", "Hand Me Down", "0.4.1", &two),
        ]);
        let pack = Pack::read(&bytes).expect("a whole pack reads");
        assert_eq!(pack.made, "2026-12-03");
        assert_eq!(pack.plugins.len(), 2);
        assert_eq!(pack.plugins[1].name, "Hand Me Down");
        assert_eq!(pack.library(&pack.plugins[0]).unwrap(), one);
        assert_eq!(
            pack.library(pack.find("hand-me-down").unwrap()).unwrap(),
            two
        );
    }

    #[test]
    fn a_pack_that_is_empty_cut_short_or_changed_says_so_and_gives_nothing() {
        let library = vec![3u8; 4000];
        let bytes = made_of(&[("stillroom", "Stillroom", "0.1.3", &library)]);
        assert!(
            Pack::read(&[])
                .unwrap_err()
                .0
                .contains("carries no plugins")
        );
        assert!(Pack::read(b"not a pack at all").is_err());
        assert!(
            Pack::read(&bytes[..bytes.len() - 5])
                .unwrap_err()
                .0
                .contains("cut short")
        );
        // One byte of the library changed: the index reads, the
        // library is refused.
        let mut changed = bytes.clone();
        let last = changed.len() - 6;
        changed[last] ^= 0x55;
        let pack = Pack::read(&changed).unwrap();
        assert!(pack.library(&pack.plugins[0]).is_err());
    }

    #[test]
    fn a_pack_may_carry_the_store_s_library_after_the_plugins() {
        let (plugin, store) = (vec![7u8; 5000], vec![9u8; 7000]);
        let with = made_with(
            &[("stillroom", "Stillroom", "0.1.3", &plugin)],
            Some(("dap_store.dll", "0.1.0", &store)),
        );
        let pack = Pack::read(&with).expect("a whole pack reads");
        let carried = pack.store.as_ref().expect("the store is carried");
        assert_eq!(
            (carried.name.as_str(), carried.version.as_str()),
            ("dap_store.dll", "0.1.0")
        );
        assert_eq!(pack.library(carried).unwrap(), store);
        assert!(carried.is(&store) && !carried.is(&plugin));
        // The plugin before it is still itself.
        assert_eq!(pack.library(&pack.plugins[0]).unwrap(), plugin);
        // Without one, a pack is as it always was.
        let without = made_of(&[("stillroom", "Stillroom", "0.1.3", &plugin)]);
        assert!(Pack::read(&without).unwrap().store.is_none());
        // Cut short in the store's library, or a file name that would
        // leave its folder: refused whole.
        assert!(Pack::read(&with[..with.len() - 5]).is_err());
        let astray = made_with(&[], Some(("..\\dap_store.dll", "0.1.0", &store)));
        assert!(Pack::read(&astray).is_err());
    }

    #[test]
    fn a_name_that_would_leave_its_folder_is_refused() {
        for name in ["..\\Windows", "a/b", "", ".hidden", "trailing."] {
            let bytes = made_of(&[("x", name, "1.0.0", &[1, 2, 3])]);
            assert!(Pack::read(&bytes).is_err(), "{name:?} was let through");
        }
    }
}
