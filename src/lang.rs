use serde::{Deserialize, Serialize};

use crate::{DeepL, Error};

/// Language type. Note: this is currently only used when fetching language meta information.
#[derive(Copy, Clone, Debug)]
pub enum LanguageType {
    /// Source language
    Source,
    /// Target language
    Target,
}

/// Information about a supported language
#[derive(Debug, Deserialize, Serialize)]
pub struct LanguageInfo {
    /// Language code (EN, DE, etc.)
    pub language: String,
    /// Name of the language in English
    pub name: String,
    /// Denotes formality support in case of target language
    #[serde(default)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub supports_formality: Option<bool>,
}

/// Generate all languages.
macro_rules! impl_language {
    ( $($lang:ident, $upper:literal, $name:literal,)* ) => {
        /// Language variants.
        ///
        /// Please note that while most [`Language`] variants are interchangeable as both source and
        /// target languages, there are exceptions. For example when translating text and documents,
        /// the following may only be used as source languages:
        /// - [`En`](Self::En)
        /// - [`Pt`](Self::Pt)
        ///
        /// and the following may only be used as target languages (representing regional variants):
        /// - [`DeCh`](Self::DeCh), [`DeDe`](Self::DeDe)
        /// - [`EnGb`](Self::EnGb), [`EnUs`](Self::EnUs)
        /// - [`Es419`](Self::Es419), [`EsEs`](Self::EsEs)
        /// - [`FrCa`](Self::FrCa), [`FrFr`](Self::FrFr)
        /// - [`PtBr`](Self::PtBr), [`PtPt`](Self::PtPt)
        /// - [`ZhHans`](Self::ZhHans), [`ZhHant`](Self::ZhHant)
        ///
        /// For the authoritative list see [`DeepL::languages`](crate::DeepL::languages).
        #[derive(Copy, Clone, Debug, PartialEq)]
        #[non_exhaustive]
        pub enum Language {
            $(
                #[doc = $name]
                $lang,
            )*
        }

        impl core::str::FromStr for Language {
            type Err = crate::Error;

            fn from_str(s: &str) -> Result<Self, Self::Err> {
                match s.to_uppercase().as_str() {
                    $(
                       $upper => Ok(Self::$lang),
                    )*
                    _ => Err(crate::lang::ParseLanguageError(s.to_string()))?,
                }
            }
        }

        impl serde::Serialize for Language {
            fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
                serializer.serialize_str(self.as_str())
            }
        }

        #[allow(unused)]
        impl Language {
            /// All [`Language`] variants.
            #[cfg(test)]
            pub(crate) const ALL: &[Language] = &[ $( Self::$lang, )* ];

            /// Get this [`Language`] as a `&str`.
            fn as_str(&self) -> &str {
                match self {
                    $(
                        Self::$lang => $upper,
                    )*
                }
            }
        }

        impl AsRef<str> for Language {
            fn as_ref(&self) -> &str {
                self.as_str()
            }
        }

        impl core::fmt::Display for Language {
            fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
                write!(f, "{}", self.as_ref())
            }
        }
    }
}

#[rustfmt::skip]
impl_language!(
    Af, "AF", " Afrikaans",
    An, "AN", " Aragonese",
    Ar, "AR", " Arabic",
    As, "AS", " Assamese",
    Ay, "AY", " Aymara",
    Az, "AZ", " Azerbaijani",
    Ba, "BA", " Bashkir",
    Be, "BE", " Belarusian",
    Bg, "BG", " Bulgarian",
    Bn, "BN", " Bengali",
    Br, "BR", " Breton",
    Bs, "BS", " Bosnian",
    Ca, "CA", " Catalan",
    Cs, "CS", " Czech",
    Cy, "CY", " Welsh",
    Da, "DA", " Danish",
    De, "DE", " German",
    DeCh, "DE-CH", " German (Swiss)",
    DeDe, "DE-DE", " German (Germany)",
    El, "EL", " Greek",
    En, "EN", " English",
    EnGb, "EN-GB", " English (British)",
    EnUs, "EN-US", " English (American)",
    Eo, "EO", " Esperanto",
    Es, "ES", " Spanish",
    Es419, "ES-419", " Spanish (Latin American)",
    EsEs, "ES-ES", " Spanish (Spain)",
    Et, "ET", " Estonian",
    Eu, "EU", " Basque",
    Fa, "FA", " Persian",
    Fi, "FI", " Finnish",
    Fr, "FR", " French",
    FrCa, "FR-CA", " French (Canadian)",
    FrFr, "FR-FR", " French (France)",
    Ga, "GA", " Irish",
    Gl, "GL", " Galician",
    Gn, "GN", " Guarani",
    Gu, "GU", " Gujarati",
    Ha, "HA", " Hausa",
    He, "HE", " Hebrew",
    Hi, "HI", " Hindi",
    Hr, "HR", " Croatian",
    Ht, "HT", " Haitian Creole",
    Hu, "HU", " Hungarian",
    Hy, "HY", " Armenian",
    Id, "ID", " Indonesian",
    Ig, "IG", " Igbo",
    Is, "IS", " Icelandic",
    It, "IT", " Italian",
    Ja, "JA", " Japanese",
    Jv, "JV", " Javanese",
    Ka, "KA", " Georgian",
    Kk, "KK", " Kazakh",
    Ko, "KO", " Korean",
    Ky, "KY", " Kyrgyz",
    La, "LA", " Latin",
    Lb, "LB", " Luxembourgish",
    Ln, "LN", " Lingala",
    Lt, "LT", " Lithuanian",
    Lv, "LV", " Latvian",
    Mg, "MG", " Malagasy",
    Mi, "MI", " Maori",
    Mk, "MK", " Macedonian",
    Ml, "ML", " Malayalam",
    Mn, "MN", " Mongolian",
    Mr, "MR", " Marathi",
    Ms, "MS", " Malay",
    Mt, "MT", " Maltese",
    My, "MY", " Burmese",
    Nb, "NB", " Norwegian (bokmål)",
    Ne, "NE", " Nepali",
    Nl, "NL", " Dutch",
    Oc, "OC", " Occitan",
    Om, "OM", " Oromo",
    Pa, "PA", " Punjabi",
    Pl, "PL", " Polish",
    Ps, "PS", " Pashto",
    Pt, "PT", " Portuguese",
    PtBr, "PT-BR", " Portuguese (Brazilian)",
    PtPt, "PT-PT", " Portuguese (European)",
    Qu, "QU", " Quechua",
    Ro, "RO", " Romanian",
    Ru, "RU", " Russian",
    Sa, "SA", " Sanskrit",
    Sk, "SK", " Slovak",
    Sl, "SL", " Slovenian",
    Sq, "SQ", " Albanian",
    Sr, "SR", " Serbian",
    St, "ST", " Sesotho",
    Su, "SU", " Sundanese",
    Sv, "SV", " Swedish",
    Sw, "SW", " Swahili",
    Ta, "TA", " Tamil",
    Te, "TE", " Telugu",
    Tg, "TG", " Tajik",
    Th, "TH", " Thai",
    Tk, "TK", " Turkmen",
    Tl, "TL", " Tagalog",
    Tn, "TN", " Tswana",
    Tr, "TR", " Turkish",
    Ts, "TS", " Tsonga",
    Tt, "TT", " Tatar",
    Uk, "UK", " Ukrainian",
    Ur, "UR", " Urdu",
    Uz, "UZ", " Uzbek",
    Vi, "VI", " Vietnamese",
    Wo, "WO", " Wolof",
    Xh, "XH", " Xhosa",
    Yi, "YI", " Yiddish",
    Zh, "ZH", " Chinese",
    ZhHans, "ZH-HANS", " Chinese (simplified)",
    ZhHant, "ZH-HANT", " Chinese (traditional)",
    Zu, "ZU", " Zulu",
);

/// Error attempting to parse a [`Language`] from a string.
#[derive(Debug)]
pub struct ParseLanguageError(String);

impl core::fmt::Display for ParseLanguageError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "invalid language: {}", self.0)
    }
}

impl std::error::Error for ParseLanguageError {}

impl DeepL {
    /// GET /languages
    ///
    /// Get information on supported languages.
    ///
    /// ## Example
    ///
    /// ```rust,no_run
    /// # use deeprl::{DeepL, LanguageType};
    /// # let dl = DeepL::new(&std::env::var("DEEPL_API_KEY").unwrap());
    /// let source_langs = dl.languages(LanguageType::Source).unwrap();
    /// assert!(!source_langs.is_empty());
    ///
    /// let language = &source_langs[0];
    /// println!("{}", language.language);
    /// println!("{}", language.name);
    /// ```
    pub fn languages(&self, lang_type: LanguageType) -> Result<Vec<LanguageInfo>, Error> {
        let url = format!("{}/languages", self.url);

        let kind = match lang_type {
            LanguageType::Source => "source",
            LanguageType::Target => "target",
        };

        // get, query "type"
        let q = vec![("type", kind)];

        let resp = self.get(url).query(&q).send().map_err(Error::Reqwest)?;

        if !resp.status().is_success() {
            return Err(Error::Response(resp.status(), resp.text().unwrap_or_default()));
        }

        Ok(resp.json()?)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use core::str::FromStr;

    #[test]
    fn language_roundtrip() {
        for &lang in Language::ALL {
            let code = lang.as_str();
            assert_eq!(Language::from_str(code).unwrap(), lang);
            assert_eq!(Language::from_str(&code.to_lowercase()).unwrap(), lang);
            // Serialized form must match the API language code
            assert_eq!(serde_json::to_string(&lang).unwrap(), format!("\"{code}\""));
        }
    }

    #[test]
    fn language_parse_error() {
        assert!(Language::from_str("XX").is_err());
        assert!(Language::from_str("").is_err());
    }
}
