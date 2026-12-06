use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
pub struct Config {
    pub voice: String,
    pub rate: String,
    pub pitch: String,
    pub prefer_linux_engine: String,
    pub test_text: String,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            voice: String::new(),
            rate: String::new(),
            pitch: String::new(),
            prefer_linux_engine: "spd-say".into(),
            test_text: "Hi, this is a test.".into(),
        }
    }
}
