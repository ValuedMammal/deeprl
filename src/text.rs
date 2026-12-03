use core::fmt;
use serde::{Deserialize, Serialize};
use serde_json::json;

use crate::{DeepL, Error, Language, builder};

/// Sets whether the translation engine should first split the input into sentences
#[derive(Debug, Copy, Clone, Serialize)]
pub enum SplitSentences {
    /// No splitting: each input text is treated as a single sentence
    #[serde(rename = "0")]
    None,
    /// By default, split on punctuation and newlines
    #[serde(rename = "1")]
    Default,
    /// Split on punctuation only, ignoring newlines
    #[serde(rename = "nonewlines")]
    NoNewlines,
}

/// Sets whether the translation engine should lean towards formal or informal language
#[derive(Debug, Copy, Clone, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Formality {
    /// Default formality
    Default,
    /// More formal
    More,
    /// Less formal
    Less,
    /// More formal if supported by target language, else default
    PreferMore,
    /// Less formal if supported by target language, else default
    PreferLess,
}

impl fmt::Display for Formality {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let s = match self {
            Self::Default => "default",
            Self::More => "more",
            Self::Less => "less",
            Self::PreferMore => "prefer_more",
            Self::PreferLess => "prefer_less",
        };
        s.fmt(f)
    }
}

/// Sets which kind of tags should be handled
#[derive(Debug, Copy, Clone, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum TagHandling {
    /// Enable XML tag handling
    Xml,
    /// Enable HTML tag handling
    Html,
}

/// An individual translation
#[derive(Debug, Deserialize)]
pub struct Translation {
    /// Detected source language
    pub detected_source_language: String,
    /// Translated text
    pub text: String,
}

/// Translation result
#[derive(Debug, Deserialize)]
pub struct TranslateTextResult {
    /// List of translations
    pub translations: Vec<Translation>,
}

// TextOptions builder
builder! {
    Text {
        @must{
            target_lang: Language,
        };
        @optional{
            source_lang: Language,
            split_sentences: SplitSentences,
            preserve_formatting: bool,
            formality: Formality,
            glossary_id: String,
            tag_handling: TagHandling,
            non_splitting_tags: Vec<String>,
            outline_detection: bool,
            splitting_tags: Vec<String>,
            ignore_tags: Vec<String>,
            text: Vec<String>,
        };
    }
}

impl DeepL {
    /// POST /translate
    ///
    /// Translate one or more text strings.
    ///
    /// To translate text all we need is to specify a target language and a chunk of text to translate.
    /// In addition, the [`TextOptions`] type exposes a number of methods used to control formatting,
    /// set a desired formality, or tell the server how to handle HTML or XML tags.
    ///
    /// ## Example
    ///
    /// Translate text.
    ///
    /// ```rust,no_run
    /// # use deeprl::*;
    /// # let dl = DeepL::new(&std::env::var("DEEPL_API_KEY").unwrap());
    /// let text = vec!["good morning"];
    /// let options = TextOptions::new(Language::Es).text(vec!["good morning".to_string()]);
    /// let res = dl.translate(options).unwrap();
    /// assert!(!res.translations.is_empty());
    /// ```
    ///
    /// Translate text inside HTML. Note we can skip translation for tags with
    /// with the special "notranslate" attribute.
    ///
    /// ```rust,no_run
    /// # use deeprl::*;
    /// # let dl = DeepL::new(&std::env::var("DEEPL_API_KEY").unwrap());
    /// let raw_html = r#"
    /// <h2 class="notranslate">Good morning.</h2>
    /// <p>To be or not to be, that is the question.</p>"#;
    ///
    /// let text = vec![raw_html.to_string()];
    /// let opt = TextOptions::new(Language::Es)
    ///     .tag_handling(TagHandling::Html)
    ///     .outline_detection(false)
    ///     .text(text);
    ///
    /// let res = dl.translate(opt).unwrap();
    /// assert!(!res.translations.is_empty());
    /// ```
    /// ## Errors
    ///
    /// If target language and (optionally provided) source language are an invalid pair.
    pub fn translate(&self, opt: TextOptions) -> Result<TranslateTextResult, Error> {
        let url = format!("{}/translate", self.url);

        let obj = match opt.text.as_ref() {
            None => return Err(Error::Api("text field must not be empty".to_string())),
            Some(text) => {
                if text.is_empty() || text.first().unwrap().is_empty() {
                    return Err(Error::Api("text field must not be empty".to_string()));
                }
                json!(opt)
            }
        };

        let resp = self.post(url).json(&obj).send().map_err(Error::Reqwest)?;

        if !resp.status().is_success() {
            return Err(Error::Response(resp.status(), resp.text().unwrap_or_default()));
        }

        Ok(resp.json()?)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    /// The request body must use the parameter names and values documented by the API.
    #[test]
    fn text_options_serialize_to_api_request_body() {
        let opt = TextOptions::new(Language::Es419)
            .source_lang(Language::En)
            .split_sentences(SplitSentences::NoNewlines)
            .preserve_formatting(true)
            .formality(Formality::PreferLess)
            .glossary_id("abc".to_string())
            .tag_handling(TagHandling::Html)
            .non_splitting_tags(vec!["b".to_string()])
            .outline_detection(false)
            .splitting_tags(vec!["p".to_string()])
            .ignore_tags(vec!["code".to_string()])
            .text(vec!["hello".to_string()]);

        let expect = json!({
            "target_lang": "ES-419",
            "source_lang": "EN",
            "split_sentences": "nonewlines",
            "preserve_formatting": true,
            "formality": "prefer_less",
            "glossary_id": "abc",
            "tag_handling": "html",
            "non_splitting_tags": ["b"],
            "outline_detection": false,
            "splitting_tags": ["p"],
            "ignore_tags": ["code"],
            "text": ["hello"],
        });
        assert_eq!(serde_json::to_value(&opt).unwrap(), expect);
    }

    /// Options that are not set must be left out of the request body, not sent as `null`.
    #[test]
    fn text_options_omit_unset_fields() {
        let opt = TextOptions::new(Language::De).text(vec!["hi".to_string()]);
        let expect = json!({
            "target_lang": "DE",
            "text": ["hi"],
        });
        assert_eq!(serde_json::to_value(&opt).unwrap(), expect);
    }

    #[test]
    fn option_enums_serialize_to_api_values() {
        fn to_json(v: impl Serialize) -> serde_json::Value {
            serde_json::to_value(v).unwrap()
        }

        assert_eq!(to_json(SplitSentences::None), json!("0"));
        assert_eq!(to_json(SplitSentences::Default), json!("1"));
        assert_eq!(to_json(SplitSentences::NoNewlines), json!("nonewlines"));

        assert_eq!(to_json(Formality::Default), json!("default"));
        assert_eq!(to_json(Formality::More), json!("more"));
        assert_eq!(to_json(Formality::Less), json!("less"));
        assert_eq!(to_json(Formality::PreferMore), json!("prefer_more"));
        assert_eq!(to_json(Formality::PreferLess), json!("prefer_less"));

        assert_eq!(to_json(TagHandling::Xml), json!("xml"));
        assert_eq!(to_json(TagHandling::Html), json!("html"));
    }
}
