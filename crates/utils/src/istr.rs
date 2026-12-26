use std::fmt;
use std::ops::Add;

pub struct Istr {
    word: Option<String>,
}

impl Istr {
    pub fn i() -> Self {
        Self::from(" ")
    }

    pub fn new() -> Self {
        Istr { word: None }
    }

    pub fn annotation(&mut self) -> &mut Self {
        if let Some(s) = &mut self.word {
            let mut result = String::with_capacity(s.len() + 16);

            for line in s.split_inclusive('\n') {
                if !line.starts_with('%') {
                    result.push_str("% ");
                }
                result.push_str(line);
            }

            *s = result;
        }

        self
    }
}

impl<'a> Istr {
    pub fn as_str(&'a self) -> &'a str {
        self.word.as_ref().map(|a| a.as_str()).unwrap_or_default()
    }
}

impl Default for Istr {
    fn default() -> Self {
        Self { word: None }
    }
}

impl From<String> for Istr {
    fn from(word: String) -> Self {
        if word.is_empty() {
            Self { word: None }
        } else {
            Self { word: Some(word) }
        }
    }
}

impl From<&str> for Istr {
    fn from(word: &str) -> Self {
        if word.is_empty() {
            Self { word: None }
        } else {
            Self {
                word: Some(word.to_owned()),
            }
        }
    }
}

impl fmt::Display for Istr {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.word.as_ref().unwrap_or(&"".to_string()))
    }
}

impl Add for Istr {
    type Output = Self;

    fn add(self, rhs: Self) -> Self::Output {
        match (self.word, rhs.word) {
            (None, other) | (other, None) => Self { word: other },
            (Some(a), Some(b)) => Self {
                word: Some(format!("{a}\n{b}")),
            },
        }
    }
}
