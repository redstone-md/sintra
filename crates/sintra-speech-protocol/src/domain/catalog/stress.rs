//! RUAccent (MIT) in its tiny mode: the dictionaries and networks that
//! restore ё and place word stress in Russian text before synthesis. The
//! files come from the `ruaccent/accentuator` Hugging Face repository at a
//! pinned revision.

use super::{Layout, ModelKind, ModelSpec, RemoteFile};
use sintra_shared::Locale;

/// Every file is fetched from this revision.
macro_rules! hub {
    ($path:literal, $sha:literal, $size:literal) => {
        RemoteFile {
            path: $path,
            url: concat!(
                "https://huggingface.co/ruaccent/accentuator/resolve/",
                "b78ae5ea1e62beaf138bed1865cd8c3b0b5ca855/",
                $path
            ),
            sha256: $sha,
            size: $size,
        }
    };
}

const FILES: &[RemoteFile] = &[
    hub!(
        "dictionary/accents_nn.json.gz",
        "8395664000b80c1afe09bfea3650945b0933482b8e3dee5bb9d429eb18c44935",
        845_996
    ),
    hub!(
        "dictionary/omographs.json.gz",
        "04a9e81c68d65f65ba493fe0110f99e79087548c2beeec3032e2b66e28706f36",
        219_047
    ),
    hub!(
        "dictionary/yo_homographs.json.gz",
        "c4ee777bbbab87f9eac838f370ad92974e079d02b21903e480c54b5f0c8c60d1",
        5_747
    ),
    hub!(
        "dictionary/yo_words.json.gz",
        "a19fa89a964a0691d9fe4ee384783e3934904891843d8f59a1c480d67947a82a",
        548_914
    ),
    hub!(
        "nn/nn_accent/model.onnx",
        "4e393144e45626f6f1062a0784ef06f921b97321a8e7b87ac2a09a892286500a",
        803_402
    ),
    hub!(
        "nn/nn_accent/vocab.txt",
        "242882b2f27800e49a6babf46867dabf6dc9b6535b600776a68815fe4d4f4382",
        140
    ),
    hub!(
        "nn/nn_omograph/tiny2/model.onnx",
        "c28840ab333be5870451a57b28839d3896e3332b791e8be29e75eb1c13338882",
        10_528_004
    ),
    hub!(
        "nn/nn_omograph/tiny2/tokenizer.json",
        "d39943ce113bf88db2556a096c7929080b8c6afedfeefa7e3c3c736ac1eb0090",
        882_532
    ),
    hub!(
        "nn/nn_yo_homograph_resolver/model.onnx",
        "42cc85bf0c4b319dfe3d89fa17b162a92fd5e1c651a657cb3d5f44978d4e70ac",
        14_332_169
    ),
    hub!(
        "nn/nn_yo_homograph_resolver/tokenizer.json",
        "f2bf174f2fe62ff11c28d56555f9c0cf16b24e162ef53bcf42ff85ebcf6ebfa8",
        126_952
    ),
];

/// The stress and ё models.
pub(super) const MODELS: &[ModelSpec] = &[ModelSpec {
    name: "ruaccent-tiny",
    kind: ModelKind::Stress,
    locale: Some(Locale::Ru),
    url: "https://huggingface.co/ruaccent/accentuator/tree/b78ae5ea1e62beaf138bed1865cd8c3b0b5ca855",
    sha256: "40a092da184a3a4b7d69df330717c99f4419fc12b3f3ce4de8982f5adfc385a6",
    size: 28_292_903,
    dir: "ruaccent-tiny",
    layout: Layout::Files(FILES),
    licence: "MIT",
}];
