use super::*;
use std::{env, str::FromStr, thread, time::Duration};

const KEY: &str = env!("DEEPL_API_KEY");

/// Translate, retrying with backoff when rate limited (429), which can happen when tests
/// send many requests in parallel.
fn translate_retry(dl: &DeepL, opt: TextOptions) -> Result<TranslateTextResult, Error> {
    let mut delay = Duration::from_millis(250);
    for _ in 0..5 {
        match dl.translate(opt.clone()) {
            Err(Error::Response(status, _)) if status == StatusCode::TOO_MANY_REQUESTS => {
                thread::sleep(delay);
                delay *= 2;
            }
            res => return res,
        }
    }
    dl.translate(opt)
}

#[test]
fn client_sets_user_agent_and_auth_headers() {
    // test set user client + app agent
    let app = "my-app/1.2.3";
    let client = reqwest::blocking::Client::builder()
        .timeout(Duration::from_secs(21))
        .build()
        .unwrap();

    let mut dl = DeepL::new(KEY);
    dl.client(client);
    dl.set_app_info(app.to_owned());

    let url = format!("{}/usage", dl.url);
    let req = dl.get(url).build().unwrap();
    let headers = req.headers();

    assert_eq!(
        headers.get("User-Agent").unwrap(),
        header::HeaderValue::from_static(app)
    );
    let auth = format!("DeepL-Auth-Key {}", KEY);
    assert_eq!(
        headers.get("Authorization").unwrap(),
        header::HeaderValue::from_str(&auth).unwrap()
    );
}

#[test]
fn usage_reports_character_limit() {
    let dl = DeepL::new(KEY);

    let resp = dl.usage();
    assert!(resp.is_ok());

    let usage = resp.unwrap();
    assert!(usage.character_limit > 0);
}

#[test]
fn language_variants_cover_all_api_languages() {
    let dl = DeepL::new(KEY);

    let source_langs = dl.languages(LanguageType::Source).unwrap();
    let target_langs = dl.languages(LanguageType::Target).unwrap();

    // test we have modeled all available langs
    let missing: Vec<String> = source_langs
        .iter()
        .chain(target_langs.iter())
        .filter(|info| Language::from_str(&info.language).is_err())
        .map(|info| format!("{} {}", info.language, info.name))
        .collect();
    assert!(missing.is_empty(), "unmodeled languages: {missing:?}");
}

#[test]
fn translate_returns_translation() {
    let dl = DeepL::new(KEY);

    let src = Language::En;
    let text = vec!["good morning".to_string()];
    let opt = TextOptions::new(Language::De).source_lang(src).text(text);

    let res = dl.translate(opt).unwrap();
    let translation = &res.translations[0];
    assert!(!translation.text.is_empty());
}

#[test]
fn translate_rejects_empty_text() {
    let dl = DeepL::new(KEY);

    let cases: Vec<Option<Vec<String>>> = vec![None, Some(vec![]), Some(vec!["".to_string()])];
    for text in cases {
        let mut opt = TextOptions::new(Language::De);
        if let Some(text) = text {
            opt = opt.text(text);
        }
        let res = dl.translate(opt);
        assert!(matches!(
            res,
            Err(Error::Api(s))
            if s.contains("empty")
        ));
    }
}

/// The API rejects unknown parameter values with a 400, so this checks every option value
/// we serialize is one the API accepts, independent of what the model outputs.
#[test]
fn translate_accepts_all_option_values() {
    let dl = DeepL::new(KEY);
    let text = || vec!["good morning".to_string()];

    for split in [
        SplitSentences::None,
        SplitSentences::Default,
        SplitSentences::NoNewlines,
    ] {
        let opt = TextOptions::new(Language::De).split_sentences(split).text(text());
        let res = translate_retry(&dl, opt);
        assert!(res.is_ok(), "{split:?}: {res:?}");
    }

    // DE supports formality
    for formality in [
        Formality::Default,
        Formality::More,
        Formality::Less,
        Formality::PreferMore,
        Formality::PreferLess,
    ] {
        let opt = TextOptions::new(Language::De).formality(formality).text(text());
        let res = translate_retry(&dl, opt);
        assert!(res.is_ok(), "{formality:?}: {res:?}");
    }

    for tag_handling in [TagHandling::Xml, TagHandling::Html] {
        let opt = TextOptions::new(Language::De).tag_handling(tag_handling).text(text());
        let res = translate_retry(&dl, opt);
        assert!(res.is_ok(), "{tag_handling:?}: {res:?}");
    }

    let opt = TextOptions::new(Language::De)
        .source_lang(Language::En)
        .preserve_formatting(true)
        .outline_detection(false)
        .tag_handling(TagHandling::Xml)
        .splitting_tags(vec!["p".to_string()])
        .non_splitting_tags(vec!["b".to_string()])
        .ignore_tags(vec!["code".to_string()])
        .text(text());
    let res = translate_retry(&dl, opt);
    assert!(res.is_ok(), "{res:?}");
}

/// A strict formality setting fails for a target language without formality support,
/// while the "prefer" variants fall back to the default.
#[test]
fn translate_strict_formality_fails_for_unsupported_target() {
    let dl = DeepL::new(KEY);
    let opt = |formality| {
        TextOptions::new(Language::EnUs)
            .formality(formality)
            .text(vec!["guten Morgen".to_string()])
    };

    let res = translate_retry(&dl, opt(Formality::Less));
    assert!(
        matches!(res, Err(Error::Response(status, _)) if status == 400),
        "{res:?}"
    );

    let res = translate_retry(&dl, opt(Formality::PreferLess));
    assert!(res.is_ok(), "{res:?}");
}

#[test]
fn translate_xml_keeps_ignored_tags_and_structure() {
    let dl = DeepL::new(KEY);

    let xml = r"
<xml>
    <head>
        <title>My English title</title>
    </head>
    <body>
        <p>Do you speak French?</p>
        <p>The red crab</p>
    </body>
</xml>"
        .to_string();

    let opt = TextOptions::new(Language::Fr)
        .source_lang(Language::En)
        .tag_handling(TagHandling::Xml)
        .outline_detection(false)
        .splitting_tags(vec!["p".to_string()])
        .ignore_tags(vec!["title".to_string()])
        .text(vec![xml]);

    let resp = dl.translate(opt).unwrap();
    let text = &resp.translations[0].text;

    // content of ignored tags is returned verbatim
    assert!(text.contains("<title>My English title</title>"), "{text}");
    // tag structure is preserved, and the rest is translated
    assert_eq!(text.matches("<p>").count(), 2, "{text}");
    assert!(!text.contains("Do you speak French?"), "{text}");
    assert!(!text.contains("The red crab"), "{text}");
}

#[test]
#[ignore]
fn document_upload_status_download() {
    let dl = DeepL::new(KEY);

    // create file
    let text = "good morning".to_string();
    let tempdir = tempfile::tempdir().unwrap();
    let path = tempdir.path().join("gm.txt");
    std::fs::write(&path, text).unwrap();

    // test upload
    let lang = Language::De;
    let opt = DocumentOptions::new(lang, path);
    let doc_resp = dl.document_upload(opt);
    assert!(doc_resp.is_ok());
    let doc = doc_resp.unwrap();
    assert!(!doc.document_id.is_empty());

    // test status
    let mut delay = Duration::from_millis(64);
    while !dl.document_status(&doc).unwrap().is_done() {
        thread::sleep(delay);
        delay *= 2;
    }

    // test download
    let path = tempdir.path().join("de.txt");
    let result = dl.document_download(doc, Some(path.clone()));
    assert!(result.is_ok());

    let content = std::fs::read_to_string(path).unwrap();
    assert!(!content.is_empty());
}

#[test]
fn glossary_language_pairs_not_empty() {
    // get supported glossary language pairs
    let dl = DeepL::new(KEY);

    let result = dl.glossary_languages().unwrap();
    let pairs = result.supported_languages;
    assert!(!pairs.is_empty());
    let first = &pairs[0];
    assert!(!first.source_lang.is_empty());
}

#[test]
fn glossaries_list() {
    // list available glossaries
    let dl = DeepL::new(KEY);

    let result = dl.glossaries().unwrap();
    let glossaries = result.glossaries;
    if !glossaries.is_empty() {
        let glos = &glossaries[0];
        assert!(glos.entry_count > 0);
    }
}

#[test]
#[ignore]
fn glossary_create_use_delete() {
    // create csv file with two glossary entries
    let dl = DeepL::new(KEY);

    // test create glossary
    let name = "my_glossary".to_string();
    let src = Language::En;
    let trg = Language::It;
    let entries = "hello,ciao\ngoodbye,ciao".to_string();
    let fmt = GlossaryEntriesFormat::Csv;

    let glossary = dl.glossary_new(name, src, trg, entries, fmt).unwrap();
    assert_eq!(glossary.entry_count, 2);
    assert!(glossary.ready);

    // test fetch entries
    let glos_id = glossary.glossary_id;
    let resp = dl.glossary_entries(&glos_id);
    assert!(resp.is_ok());
    let entries = resp.unwrap();
    assert_eq!(entries.len(), 2);

    // test translate with glossary
    let text = vec!["goodbye".to_string()];
    let opts = TextOptions::new(Language::It)
        .source_lang(Language::En)
        .preserve_formatting(true)
        .glossary_id(glos_id.clone())
        .text(text);

    let result = translate_retry(&dl, opts).unwrap();
    let translations = result.translations;
    assert_eq!(translations[0].text, "ciao");

    // test delete
    dl.glossary_delete(&glos_id).unwrap();
    thread::sleep(Duration::from_secs(1));

    // deleted glossary id is 404
    let resp = dl.glossary_info(&glos_id);
    assert!(matches!(
        resp,
        Err(Error::Response(code, ..)) if code == StatusCode::NOT_FOUND,
    ));
}

#[test]
fn translate_rejects_invalid_language_pair() {
    let dl = DeepL::new(KEY);

    // translate using an invalid match
    let res = dl.translate(
        TextOptions::new(
            // bad target lang
            Language::Pt,
        )
        // bad source lang
        .source_lang(Language::EnGb)
        .text(vec!["good morning".to_string()]),
    );
    assert!(res.is_err());
}

#[test]
fn translate_html_skips_notranslate_elements() {
    let dl = DeepL::new(KEY);

    let html = r#"
<h2 class="notranslate">good morning</h2>
<p>good morning</p>"#
        .to_string();

    let text = vec![html];
    let opt = TextOptions::new(Language::Es)
        .tag_handling(TagHandling::Html)
        .outline_detection(false)
        .text(text);
    let trans = dl.translate(opt).unwrap().translations;

    let text = &trans[0].text;

    // the notranslate element is returned verbatim, the rest is translated
    assert!(text.contains(r#"<h2 class="notranslate">good morning</h2>"#), "{text}");
    assert_eq!(text.matches("good morning").count(), 1, "{text}");
    assert_eq!(text.matches("<p>").count(), 1, "{text}");
}
