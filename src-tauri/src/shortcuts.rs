use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Shortcuts {
    pub palette: String,
    pub history: String,
    pub prediction: String,
}

impl Shortcuts {
    pub fn keys(&self) -> [&str; 3] {
        [&self.palette, &self.history, &self.prediction]
    }

    pub fn valid(&self) -> bool {
        let keys = self.keys();
        keys.iter().enumerate().all(|(i, &key)| {
            let supported = match key.as_bytes() {
                [letter] => b"ABEFGKLNOPRTUVWY".contains(letter),
                [b'X', b'a'..=b'z'] => true,
                [b'F', b'5'..=b'9'] | [b'F', b'1', b'0'..=b'2'] => true,
                _ => false,
            };
            key == "off" || (supported && !keys[..i].contains(&key))
        })
    }

    pub fn from_options(options: &Value) -> Self {
        if let Some(keys) = serde_json::from_value::<Self>(options["shortcuts"].clone())
            .ok()
            .filter(Self::valid)
        {
            return keys;
        }
        let history = match options["shortcut"].as_str() {
            Some(key @ ("G" | "O" | "off")) => key,
            _ => "R",
        };
        Self {
            palette: if history == "G" { "Xk" } else { "G" }.into(),
            history: history.into(),
            prediction: "Xn".into(),
        }
    }
}
