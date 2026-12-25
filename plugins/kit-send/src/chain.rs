//! The chain that starts here, as a person says it is: what comes
//! after this Kit Send on its track, in order, and where that ends.
//! It is kept with the project and is there for whoever looks at this
//! instance (`kit::look`), which is Kit Introspect. Nothing here is
//! heard, and with the editor shut nothing is done.

use kit::look::CHAIN;
use kit::{Hand, Peer, Side};
use kit_probe::chain::{Chain, Ours};
use kit_probe::pictures;
use serde_json::{Value, json};
use std::path::PathBuf;
use std::time::{Duration, Instant};

// How long after the page was last heard from it is taken to be shut,
// and how often the others that are open are gone over until then.
const SHUT: Duration = Duration::from_secs(3);
const LOOKS: Duration = Duration::from_millis(500);

/// The side of it. The page says `{open: true}` when it opens and
/// something at least each second; `{chain}` is the whole chain as it
/// now is, `{picture, for}` one to be kept and `{want}` the name of one
/// to be shown. It is told `chain`, `who`, `kept` and `picture`.
pub struct Head {
    home: Option<PathBuf>,
    page: Option<Instant>,
    looked: Option<Instant>,
    /// What the page was last told of each.
    chain: Option<String>,
    who: Option<String>,
}

impl Head {
    /// `home` is where the pictures are kept.
    pub fn new(home: Option<PathBuf>) -> Self {
        Self {
            home,
            page: None,
            looked: None,
            chain: None,
            who: None,
        }
    }

    fn chain(hand: &Hand) -> Chain {
        let bytes = hand.keep().get(CHAIN).unwrap_or_default();
        Chain::parse(&String::from_utf8_lossy(&bytes))
    }

    fn keep(&self, packed: &str) -> Value {
        let name = pictures::unpacked(packed)
            .and_then(|bytes| pictures::keep(self.home.as_deref()?, &bytes));
        match name {
            Some(name) => json!({ "name": name }),
            None => json!({ "trouble": "That could not be kept as a picture" }),
        }
    }

    // A picture as a page can show it, or nothing where it is gone.
    fn shown(&self, name: &str) -> Value {
        let bytes = self
            .home
            .as_deref()
            .and_then(|home| pictures::at(home, name))
            .and_then(|path| std::fs::read(path).ok());
        let kind = match name.ends_with(".png") {
            true => "png",
            false => "jpeg",
        };
        let data = bytes.map(|bytes| {
            let packed = pictures::packed(&bytes);
            format!("data:image/{kind};base64,{packed}")
        });
        json!({ "kind": "picture", "name": name, "data": data })
    }
}

fn ours(peer: &Peer) -> Ours {
    Ours {
        id: peer.id,
        uid: peer.uid,
        plugin: peer.name.clone(),
        track: peer.track.clone(),
        called: peer.called.clone(),
    }
}

// Says `said` of `kind`, if that is not what was last said.
fn tell(hand: &Hand, last: &mut Option<String>, said: Value) {
    let text = said.to_string();
    if last.as_ref() != Some(&text) {
        hand.say(&text);
        *last = Some(text);
    }
}

impl Side for Head {
    fn hear(&mut self, message: &str, hand: &Hand) {
        let Ok(said) = serde_json::from_str::<Value>(message) else {
            return;
        };
        self.page = Some(Instant::now());
        if said["open"] == true {
            (self.chain, self.who, self.looked) = (None, None, None);
        }
        if let Some(chain) = said.get("chain") {
            let chain = Chain::read(chain);
            match chain == Chain::default() {
                true => hand.keep().remove(CHAIN),
                false => {
                    hand.keep().put(CHAIN, chain.write().to_string().as_bytes());
                }
            }
            // The page has it already, and may be typing in it.
            self.chain = Some(json!({ "kind": "chain", "chain": chain.write() }).to_string());
        }
        if let Some(packed) = said["picture"].as_str() {
            let mut kept = self.keep(packed);
            kept["kind"] = json!("kept");
            kept["for"] = said["for"].clone();
            hand.say(&kept.to_string());
        }
        if let Some(name) = said["want"].as_str() {
            hand.say(&self.shown(name).to_string());
        }
    }

    fn tick(&mut self, hand: &Hand) {
        let there = self.page.is_some_and(|at| at.elapsed() < SHUT);
        let due = self.looked.is_none_or(|at| at.elapsed() >= LOOKS);
        if !there || !due {
            return;
        }
        self.looked = Some(Instant::now());
        let chain = Self::chain(hand);
        tell(
            hand,
            &mut self.chain,
            json!({ "kind": "chain", "chain": chain.write() }),
        );
        let all: Vec<Value> = hand
            .others()
            .here()
            .iter()
            .map(|peer| {
                let one = ours(peer);
                let mut said = one.write();
                said["label"] = json!(one.label());
                said
            })
            .collect();
        tell(hand, &mut self.who, json!({ "kind": "who", "all": all }));
    }
}
