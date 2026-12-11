//! Piper voices from the sherpa-onnx `tts-models` release.
//!
//! Each archive was downloaded and hashed; the licence is the one in its
//! `MODEL_CARD`. The networks are MIT; what limits use is the training data,
//! so voices whose dataset is non-commercial or unclear have
//! `commercial: false`. `gain_db` brings each voice's speech to -20 dBFS
//! RMS, measured on the same sentence with `sintra-speech say`
//! (docs/speech.md#voices).

use super::piper::{info, piper};
use super::{Gender, ModelSpec};
use sintra_shared::Locale;

/// What a preview says, per language.
pub const fn sample_text(locale: Locale) -> &'static str {
    match locale {
        Locale::Ru => "Привет! Я Синтра. Вот так звучит мой голос.",
        Locale::En => "Hi! I'm Sintra. This is how my voice sounds.",
    }
}

use Gender::{Female, Male};

/// Every voice, Russian first; the first of each language is its default.
pub(super) const VOICES: &[ModelSpec] = &[
    piper!(
        "piper-ru-dmitri",
        Ru,
        "ru_RU-dmitri-medium",
        "c86d0803737de13d441923ff3b3f309482fab8d7af3ec85949942809eb9a3660",
        67_188_551,
        "MIT voice, CC0 dataset",
        info(
            "Dmitri",
            "RU",
            Male,
            &[
                "дмитрий",
                "дмитрия",
                "дмитрием",
                "дмитри",
                "дима",
                "dmitri",
                "dmitry"
            ],
            true,
            1.8
        )
    ),
    piper!(
        "piper-ru-denis",
        Ru,
        "ru_RU-denis-medium",
        "efa4c18e0b5e32b81d1b6df36b9d312831e5d545200e27848ef926a4cd930300",
        67_190_991,
        "MIT voice, CC0 dataset",
        info(
            "Denis",
            "RU",
            Male,
            &["денис", "дениса", "денисом", "denis"],
            true,
            0.4
        )
    ),
    piper!(
        "piper-ru-irina",
        Ru,
        "ru_RU-irina-medium",
        "1fc0f54e5e084fe287c07909f2f6e0ba6d857864cf800e3ab80286a4e8233008",
        67_153_308,
        "MIT voice, dataset licence not stated",
        info(
            "Irina",
            "RU",
            Female,
            &["ирина", "ирины", "ирину", "ириной", "ира", "irina"],
            false,
            4.7
        )
    ),
    piper!(
        "piper-ru-ruslan",
        Ru,
        "ru_RU-ruslan-medium",
        "0690b1cad01f86e8db9ba988af24898bdc1af774e23cb2e46b9c730269b6fd83",
        67_210_684,
        "MIT voice, RUSLAN dataset CC BY-NC-SA 4.0 (non-commercial)",
        info(
            "Ruslan",
            "RU",
            Male,
            &["руслан", "руслана", "русланом", "ruslan"],
            false,
            5.2
        )
    ),
    piper!(
        "piper-en-ljspeech",
        En,
        "en_US-ljspeech-medium",
        "3dfb4b759d8be032a4903a9538d128b0fda2a06ab1de6cbc2d93a97e2dd83dba",
        67_169_893,
        "MIT voice, public-domain dataset",
        info(
            "Linda",
            "US",
            Female,
            &["linda", "ljspeech", "линда"],
            true,
            3.0
        )
    ),
    piper!(
        "piper-en-amy",
        En,
        "en_US-amy-medium",
        "9a5d1fc497f85e8022b785bff5f8105203b1e33099ee6265203efc70b0cb0264",
        67_223_746,
        "MIT voice, mimic3 dataset (licence not stated)",
        info("Amy", "US", Female, &["amy", "эми"], false, 0.4)
    ),
    piper!(
        "piper-en-kristin",
        En,
        "en_US-kristin-medium",
        "c2206f572df2956c50b1ae3367eebce3853c663e890cba8048cd62b1e4dbe6c7",
        67_259_230,
        "MIT voice, public-domain dataset (LibriVox)",
        info(
            "Kristin",
            "US",
            Female,
            &["kristin", "kristen", "кристин", "кристина"],
            true,
            2.0
        )
    ),
    piper!(
        "piper-en-lessac",
        En,
        "en_US-lessac-medium",
        "9e3febfacf0abf4270172d2958bcec246032b7e88efc2720840cc80c93de334e",
        67_230_653,
        "MIT voice, Blizzard 2013 Lessac dataset (non-commercial research only)",
        info("Lessac", "US", Female, &["lessac", "лессак"], false, -1.9)
    ),
    piper!(
        "piper-en-joe",
        En,
        "en_US-joe-medium",
        "261b903a1fb2ce621e2b5b14233cd41223c3b9f9590f896c11daee4df22d9bd3",
        67_169_394,
        "MIT voice, CC0 dataset",
        info("Joe", "US", Male, &["joe", "джо"], true, 2.6)
    ),
    piper!(
        "piper-en-john",
        En,
        "en_US-john-medium",
        "d90362cfa48e429d3096f644785184446145b6e38216f2eaf4c0601b8aad5a36",
        67_249_181,
        "MIT voice, public-domain dataset (LibriVox)",
        info("John", "US", Male, &["john", "джон", "джона"], true, 7.5)
    ),
    piper!(
        "piper-en-bryce",
        En,
        "en_US-bryce-medium",
        "f35bb77ddecdf229798e850d1c77ded839d4179879be8b90da5f82e7beb538f2",
        67_278_133,
        "MIT voice, public-domain dataset",
        info(
            "Bryce",
            "US",
            Male,
            &["bryce", "брайс", "брайса"],
            true,
            2.3
        )
    ),
    piper!(
        "piper-en-ryan",
        En,
        "en_US-ryan-medium",
        "c546af78b6395b4e7c4ce1ed899438b64426a362f5d4ec5fecd090ded9ad7505",
        67_213_100,
        "MIT voice, RyanSpeech dataset CC BY-NC-SA 4.0 (non-commercial)",
        info("Ryan", "US", Male, &["ryan", "райан", "райана"], false, 0.6)
    ),
    piper!(
        "piper-en-hfc-female",
        En,
        "en_US-hfc_female-medium",
        "3fffdceb0c65bd9415a085d09c3cb88cc82f9d74a6ca453f8ce7fc5eaee81ff8",
        67_228_166,
        "MIT voice, Hi-Fi-CAPTAIN dataset CC BY-NC-SA 4.0 (non-commercial)",
        info(
            "Hi-Fi female",
            "US",
            Female,
            &["hifi", "хайфай"],
            false,
            4.5
        )
    ),
    piper!(
        "piper-en-hfc-male",
        En,
        "en_US-hfc_male-medium",
        "76388f84acfca8ba5c0ed1636a26ada14c598abd52e76f110d4756fe326fc5f2",
        67_214_049,
        "MIT voice, Hi-Fi-CAPTAIN dataset CC BY-NC-SA 4.0 (non-commercial)",
        info("Hi-Fi male", "US", Male, &[], false, 6.0)
    ),
    piper!(
        "piper-en-gb-alba",
        En,
        "en_GB-alba-medium",
        "fcd45962906933eec4431d3688f7d74aaac8713c87c6717f91fd3b23463aa1a1",
        67_212_349,
        "MIT voice, CC BY 4.0 dataset",
        info("Alba", "GB", Female, &["alba", "альба"], true, 4.0)
    ),
    piper!(
        "piper-en-gb-cori",
        En,
        "en_GB-cori-medium",
        "49c9a5361bbdd95d7ca9687c4de11e5908481f65e7c7c368960df79949fdac2b",
        67_257_412,
        "MIT voice, public-domain dataset (LibriVox)",
        info("Cori", "GB", Female, &["cori", "corey", "кори"], true, 4.0)
    ),
    piper!(
        "piper-en-gb-jenny",
        En,
        "en_GB-jenny_dioco-medium",
        "a0888024569bafbefc05a4b48ddf8419d8dbbf3205f4af37cf7c6f1a87cc20c5",
        67_225_842,
        "MIT voice, Jenny (Dioco) dataset under its own licence",
        info("Jenny", "GB", Female, &["jenny", "дженни"], false, 3.4)
    ),
    piper!(
        "piper-en-gb-alan",
        En,
        "en_GB-alan-medium",
        "a48d4017da0f77668b27bed63fe6e04dd64c6397e1fadad4f460efb0ef7c9012",
        67_220_121,
        "MIT voice, mimic3 dataset (licence not stated)",
        info("Alan", "GB", Male, &["alan", "алан", "алана"], false, -2.8)
    ),
    piper!(
        "piper-en-gb-northern-male",
        En,
        "en_GB-northern_english_male-medium",
        "2bb2c1e709f58c11f17c693b3b38f500e110e7f54f2651774ec48b8d41f12c55",
        67_210_490,
        "MIT voice, CC BY-SA 4.0 dataset (OpenSLR 83)",
        info(
            "Northern English male",
            "GB",
            Male,
            &["northern", "northern english", "северный"],
            true,
            0.1
        )
    ),
];
