# Configuration

`incognito` can tune detection as an ensemble of detectors: choose an operating mode, then override
thresholds, weights and enables per detector or per entity type. Defaults are conservative and keep
the existing high-precision detectors.

## Operating modes

| Mode | Default minimum score | Intent |
|---|---:|---|
| `high_recall` | `0.0` | Keep weak candidates; best when missing PII is worse than a false alarm |
| `balanced` | `0.35` | Default; keeps current built-in rules and clear-confidence model findings |
| `high_precision` | `0.45` | Drops weak phone/model findings; best when over-redaction is costly |

The minimum score applies after weights and before overlap resolution. A setting can raise or lower
it:

```sh
incognito --mode high_precision input.txt
incognito --mode high_recall --min-score 0.2 input.txt
```

## Per-detector and per-entity settings

Settings are keyed by detector name (`email_address`, `phone_number`, `gravitee-bert-small`, or
your own detector's name) and by entity type name (`EMAIL_ADDRESS`, `PHONE_NUMBER`, `PERSON`, ...).
Names are matched case-insensitively.

| Setting | Meaning |
|---|---|
| `enabled` | Skip a detector or drop an entity type when `false` |
| `threshold` | Minimum effective score; entity threshold overrides detector threshold, which overrides the global threshold |
| `weight` | Multiplier on finding scores before thresholding and overlap resolution |

Weights multiply when both a detector and entity override apply. Scores are clamped to `0.0..=1.0`.
Overlap resolution still prefers higher score, then longer span, then the earlier detector.

```toml
mode = "balanced"

[detectors.phone_number]
threshold = 0.45

[entities.DATE]
threshold = 0.5
weight = 0.8

[detectors.gravitee-bert-small]
weight = 0.9
```

## Config files, environment and flags

Configuration is merged in this order (later wins):

1. Mode defaults and built-in detector defaults.
2. The TOML config file: `$INCOGNITO_CONFIG`, `--config <PATH>`, or
   `$XDG_CONFIG_HOME/incognito/config.toml` (usually `~/.config/incognito/config.toml`).
3. Environment variables with the `INCOGNITO_` prefix; nested keys use `__` and map keys are
   normalized, for example `INCOGNITO_MODE=high_precision`,
   `INCOGNITO_DETECTORS__PHONE_NUMBER__THRESHOLD=0.45`, or
   `INCOGNITO_ENTITIES__DATE__WEIGHT=0.8`. `INCOGNITO_CONFIG` and `INCOGNITO_MODEL_DIR` are not
   treated as configuration keys.
4. Command-line flags: `--mode` and `--min-score`.

Unknown keys and invalid scores/weights are errors.

```sh
incognito config path    # print the config file path
incognito config init    # write a commented template (fails if it exists)
incognito config show    # print the resolved configuration in TOML
```

Library users can build the same configuration directly:

```rust
use incognito::{AnalysisConfig, DetectorConfig, Engine, OperatingMode};

let config = AnalysisConfig::new(OperatingMode::HighPrecision)
    .with_detector(
        "phone_number",
        DetectorConfig {
            threshold: Some(0.5),
            weight: 0.5,
            ..DetectorConfig::default()
        },
    );
config.validate().expect("valid configuration");
let engine = Engine::new().with_config(config);
```

The evaluation harness accepts the same settings without a product config file through
`--analysis-config <analysis.toml>`, `--mode`, and `--min-score`, and records the resolved
`analysis_config` in in-process predictor metadata for reproducible tuning runs.
