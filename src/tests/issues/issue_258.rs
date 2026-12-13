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

// Test case for https://github.com/adobe/xmp-toolkit-rs/issues/258:
// Creating struct and array nodes requires passing a null value to C++.

use crate::{XmpMeta, XmpValue};

const ABL_FR: &str = "https://ns.ableton.com/xmp/fs-resources/1.0/";

#[test]
fn array_of_structs_containing_arrays() {
    XmpMeta::register_namespace(ABL_FR, "ablFR").unwrap();

    let mut m = XmpMeta::new().unwrap();

    m.append_array_item(
        ABL_FR,
        &XmpValue::from("items").set_is_array(true),
        &XmpValue::from("").set_is_struct(true),
    )
    .unwrap();

    let item_path = XmpMeta::compose_array_item_path(ABL_FR, "items", 1).unwrap();

    m.set_struct_field(
        ABL_FR,
        &item_path,
        ABL_FR,
        "filePath",
        &"Clap Beholder 1.wav".into(),
    )
    .unwrap();

    m.set_struct_field(
        ABL_FR,
        &item_path,
        ABL_FR,
        "keywords",
        &XmpValue::from("").set_is_array(true),
    )
    .unwrap();

    let keywords_path =
        XmpMeta::compose_struct_field_path(ABL_FR, &item_path, ABL_FR, "keywords").unwrap();

    for keyword in ["Creator|Native Instruments", "Drums|Clap"] {
        m.append_array_item(
            ABL_FR,
            &XmpValue::from(keywords_path.as_str()).set_is_array(true),
            &keyword.into(),
        )
        .unwrap();
    }

    assert_eq!(m.array_len(ABL_FR, "items"), 1);
    assert!(m.property(ABL_FR, &item_path).unwrap().is_struct());

    assert_eq!(
        m.struct_field(ABL_FR, &item_path, ABL_FR, "filePath")
            .unwrap()
            .value,
        "Clap Beholder 1.wav"
    );

    let keywords: Vec<String> = m
        .property_array(ABL_FR, &keywords_path)
        .map(|keyword| keyword.value)
        .collect();

    assert_eq!(keywords, ["Creator|Native Instruments", "Drums|Clap"]);
}
