// Copyright 2026 Adobe. All rights reserved.
// This file is licensed to you under the Apache License,
// Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0)
// or the MIT license (http://opensource.org/licenses/MIT),
// at your option.

// Unless required by applicable law or agreed to in writing,
// this software is distributed on an "AS IS" BASIS, WITHOUT
// WARRANTIES OR REPRESENTATIONS OF ANY KIND, either express or
// implied. See the LICENSE-MIT and LICENSE-APACHE files for the
// specific language governing permissions and limitations under
// each license.

// Test case for https://github.com/adobe/xmp-toolkit-rs/issues/266:
// `XmpMeta::localized_text` doesn't look for partial matches by generic
// language.

use crate::{xmp_ns, XmpMeta};

fn title(meta: &XmpMeta, generic_lang: Option<&str>, specific_lang: &str) -> (String, String) {
    let (value, actual_lang) = meta
        .localized_text(xmp_ns::DC, "title", generic_lang, specific_lang)
        .unwrap();

    (value.value, actual_lang)
}

fn meta_with_en_and_es_titles() -> XmpMeta {
    let mut meta = XmpMeta::new().unwrap();

    meta.set_localized_text(xmp_ns::DC, "title", Some("en"), "en-US", "The Title")
        .unwrap();

    meta.set_localized_text(xmp_ns::DC, "title", Some("es"), "es-ES", "El Título")
        .unwrap();

    meta
}

#[test]
fn get_matches_generic_lang() {
    let meta = meta_with_en_and_es_titles();

    let spanish = ("El Título".to_owned(), "es-ES".to_owned());
    let default = ("The Title".to_owned(), "x-default".to_owned());

    assert_eq!(title(&meta, Some("es"), "es-ES"), spanish);
    assert_eq!(title(&meta, Some("es"), "es-AR"), spanish);

    // Without a usable generic language, the `x-default` item is chosen.
    assert_eq!(title(&meta, None, "es-AR"), default);
    assert_eq!(title(&meta, Some(""), "es-AR"), default);
    assert_eq!(title(&meta, Some("fr"), "fr-CA"), default);
}

#[test]
fn set_updates_single_generic_match() {
    let mut meta = meta_with_en_and_es_titles();

    // `es-ES` is the only match for `es`, so that item is updated and no
    // `es-AR` item is created.
    meta.set_localized_text(xmp_ns::DC, "title", Some("es"), "es-AR", "Otro Título")
        .unwrap();

    assert_eq!(meta.array_len(xmp_ns::DC, "title"), 3);

    assert_eq!(
        title(&meta, None, "es-ES"),
        ("Otro Título".to_owned(), "es-ES".to_owned())
    );

    assert_eq!(
        title(&meta, None, "x-default"),
        ("The Title".to_owned(), "x-default".to_owned())
    );
}

#[test]
fn set_without_generic_lang_adds_item() {
    let mut meta = meta_with_en_and_es_titles();

    meta.set_localized_text(xmp_ns::DC, "title", None, "es-AR", "Otro Título")
        .unwrap();

    assert_eq!(meta.array_len(xmp_ns::DC, "title"), 4);

    assert_eq!(
        title(&meta, None, "es-ES"),
        ("El Título".to_owned(), "es-ES".to_owned())
    );

    assert_eq!(
        title(&meta, None, "es-AR"),
        ("Otro Título".to_owned(), "es-AR".to_owned())
    );
}
