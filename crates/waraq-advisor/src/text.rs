/// The interface language.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Lang {
    #[default]
    Ar,
    En,
}

/// One text in both languages.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct L {
    pub ar: String,
    pub en: String,
}

impl L {
    pub fn new(ar: impl Into<String>, en: impl Into<String>) -> L {
        L { ar: ar.into(), en: en.into() }
    }

    /// The same text in both languages (a column name, a number).
    pub fn same(text: impl Into<String>) -> L {
        let text = text.into();
        L { ar: text.clone(), en: text }
    }

    pub fn get(&self, lang: Lang) -> &str {
        match lang {
            Lang::Ar => &self.ar,
            Lang::En => &self.en,
        }
    }
}
