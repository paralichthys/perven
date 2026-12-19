# Perven Parser Evaluation

- Dataset version: `1.0.0`
- Dataset FNV-1a64: `46dcc67c4cfe5ed3`
- Parser fingerprint FNV-1a64: `32511ff62e923042`
- Evaluator fingerprint FNV-1a64: `7419764172629273`
- Parser Git revision: `8e9bba8`
- Rust compiler: `rustc 1.100.1 (20ddd0171 2026-11-25)`
- Defects4J source revision: `8c16da8230843cdc918eaf4ddb449637f02b83c6`

## Dataset Statistics

| Dataset | Cases | Groups | Supported valid | Unsupported valid | Malformed | Projects |
|---|---:|---:|---:|---:|---:|---:|
| defects4j-development | 2 | 2 | 2 | 0 | 0 | 2 |
| defects4j-held-out | 2 | 2 | 2 | 0 | 0 | 2 |
| external-projects | 3 | 3 | 2 | 1 | 0 | 3 |
| synthetic-robustness | 10 | 1 | 8 | 0 | 2 | 1 |

## Overall Metrics

| Scope (cases; valid supported) | Parse success | Exact structure | Exception | Frame P / R / F1 | Source | Cause | Suppressed | Panic | Error match |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| overall (n=17; valid=14) | 100.00% | 100.00% | 100.00% | 100.00% / 100.00% / 100.00% | 100.00% | 100.00% | 100.00% | 0.00% | 100.00% |

## Per-dataset Results

| Scope (cases; valid supported) | Parse success | Exact structure | Exception | Frame P / R / F1 | Source | Cause | Suppressed | Panic | Error match |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| defects4j-development (n=2; valid=2) | 100.00% | 100.00% | 100.00% | 100.00% / 100.00% / 100.00% | 100.00% | n/a | n/a | 0.00% | n/a |
| defects4j-held-out (n=2; valid=2) | 100.00% | 100.00% | 100.00% | 100.00% / 100.00% / 100.00% | 100.00% | n/a | n/a | 0.00% | n/a |
| external-projects (n=3; valid=2) | 100.00% | 100.00% | 100.00% | 100.00% / 100.00% / 100.00% | 100.00% | n/a | n/a | 0.00% | 100.00% |
| synthetic-robustness (n=10; valid=8) | 100.00% | 100.00% | 100.00% | 100.00% / 100.00% / 100.00% | 100.00% | 100.00% | 100.00% | 0.00% | 100.00% |

## Per-project Results

| Scope (cases; valid supported) | Parse success | Exact structure | Exception | Frame P / R / F1 | Source | Cause | Suppressed | Panic | Error match |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| defects4j-development/Chart (n=1; valid=1) | 100.00% | 100.00% | 100.00% | 100.00% / 100.00% / 100.00% | 100.00% | n/a | n/a | 0.00% | n/a |
| defects4j-development/JacksonCore (n=1; valid=1) | 100.00% | 100.00% | 100.00% | 100.00% / 100.00% / 100.00% | 100.00% | n/a | n/a | 0.00% | n/a |
| defects4j-held-out/JacksonDatabind (n=1; valid=1) | 100.00% | 100.00% | 100.00% | 100.00% / 100.00% / 100.00% | 100.00% | n/a | n/a | 0.00% | n/a |
| defects4j-held-out/Lang (n=1; valid=1) | 100.00% | 100.00% | 100.00% | 100.00% / 100.00% / 100.00% | 100.00% | n/a | n/a | 0.00% | n/a |
| external-projects/Spring Framework / Spring Boot (n=1; valid=1) | 100.00% | 100.00% | 100.00% | 100.00% / 100.00% / 100.00% | 100.00% | n/a | n/a | 0.00% | n/a |
| external-projects/Strimzi / Apache Kafka (n=1; valid=0) | n/a | n/a | n/a | n/a / n/a / n/a | n/a | n/a | n/a | 0.00% | 100.00% |
| external-projects/elasticsearch-hadoop (n=1; valid=1) | 100.00% | 100.00% | 100.00% | 100.00% / 100.00% / 100.00% | 100.00% | n/a | n/a | 0.00% | n/a |
| synthetic-robustness/Synthetic (n=10; valid=8) | 100.00% | 100.00% | 100.00% | 100.00% / 100.00% / 100.00% | 100.00% | 100.00% | 100.00% | 0.00% | 100.00% |

## Per-feature Results

| Scope (cases; valid supported) | Parse success | Exact structure | Exception | Frame P / R / F1 | Source | Cause | Suppressed | Panic | Error match |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| abbreviated_frames (n=2; valid=2) | 100.00% | 100.00% | 100.00% | 100.00% / 100.00% / 100.00% | 100.00% | 100.00% | 100.00% | 0.00% | n/a |
| constructor_frame (n=1; valid=1) | 100.00% | 100.00% | 100.00% | 100.00% / 100.00% / 100.00% | 100.00% | n/a | n/a | 0.00% | n/a |
| empty_source (n=1; valid=0) | n/a | n/a | n/a | n/a / n/a / n/a | n/a | n/a | n/a | 0.00% | 100.00% |
| exception_message (n=1; valid=1) | 100.00% | 100.00% | 100.00% | 100.00% / 100.00% / 100.00% | 100.00% | n/a | n/a | 0.00% | n/a |
| extended_logging_suffix (n=1; valid=0) | n/a | n/a | n/a | n/a / n/a / n/a | n/a | n/a | n/a | 0.00% | 100.00% |
| jar_annotation (n=1; valid=0) | n/a | n/a | n/a | n/a / n/a / n/a | n/a | n/a | n/a | 0.00% | 100.00% |
| line_number_change (n=1; valid=1) | 100.00% | 100.00% | 100.00% | 100.00% / 100.00% / 100.00% | 100.00% | 100.00% | 100.00% | 0.00% | n/a |
| malformed_frame (n=2; valid=0) | n/a | n/a | n/a | n/a / n/a / n/a | n/a | n/a | n/a | 0.00% | 100.00% |
| missing_source (n=1; valid=0) | n/a | n/a | n/a | n/a / n/a / n/a | n/a | n/a | n/a | 0.00% | 100.00% |
| module_prefix (n=2; valid=2) | 100.00% | 100.00% | 100.00% | 100.00% / 100.00% / 100.00% | 100.00% | 100.00% | 100.00% | 0.00% | n/a |
| multiline_message (n=2; valid=2) | 100.00% | 100.00% | 100.00% | 100.00% / 100.00% / 100.00% | 100.00% | n/a | n/a | 0.00% | n/a |
| mutation (n=9; valid=7) | 100.00% | 100.00% | 100.00% | 100.00% / 100.00% / 100.00% | 100.00% | 100.00% | 100.00% | 0.00% | 100.00% |
| native_method (n=3; valid=3) | 100.00% | 100.00% | 100.00% | 100.00% / 100.00% / 100.00% | 100.00% | 100.00% | 100.00% | 0.00% | n/a |
| nested_cause (n=1; valid=1) | 100.00% | 100.00% | 100.00% | 100.00% / 100.00% / 100.00% | 100.00% | 100.00% | 100.00% | 0.00% | n/a |
| nested_causes (n=1; valid=1) | 100.00% | 100.00% | 100.00% | 100.00% / 100.00% / 100.00% | 100.00% | 100.00% | 100.00% | 0.00% | n/a |
| nested_class_name (n=1; valid=1) | 100.00% | 100.00% | 100.00% | 100.00% / 100.00% / 100.00% | 100.00% | n/a | n/a | 0.00% | n/a |
| reflection (n=1; valid=1) | 100.00% | 100.00% | 100.00% | 100.00% / 100.00% / 100.00% | 100.00% | n/a | n/a | 0.00% | n/a |
| repeated_callsite (n=1; valid=1) | 100.00% | 100.00% | 100.00% | 100.00% / 100.00% / 100.00% | 100.00% | n/a | n/a | 0.00% | n/a |
| source_context (n=2; valid=2) | 100.00% | 100.00% | 100.00% | 100.00% / 100.00% / 100.00% | 100.00% | n/a | n/a | 0.00% | n/a |
| source_line (n=5; valid=5) | 100.00% | 100.00% | 100.00% | 100.00% / 100.00% / 100.00% | 100.00% | n/a | n/a | 0.00% | n/a |
| source_without_line (n=1; valid=1) | 100.00% | 100.00% | 100.00% | 100.00% / 100.00% / 100.00% | 100.00% | 100.00% | 100.00% | 0.00% | n/a |
| standard_header (n=3; valid=3) | 100.00% | 100.00% | 100.00% | 100.00% / 100.00% / 100.00% | 100.00% | n/a | n/a | 0.00% | n/a |
| suppressed (n=1; valid=1) | 100.00% | 100.00% | 100.00% | 100.00% / 100.00% / 100.00% | 100.00% | 100.00% | 100.00% | 0.00% | n/a |
| suppressed_exception (n=1; valid=1) | 100.00% | 100.00% | 100.00% | 100.00% / 100.00% / 100.00% | 100.00% | 100.00% | 100.00% | 0.00% | n/a |
| thread_header (n=1; valid=1) | 100.00% | 100.00% | 100.00% | 100.00% / 100.00% / 100.00% | 100.00% | n/a | n/a | 0.00% | n/a |
| unknown_source (n=2; valid=2) | 100.00% | 100.00% | 100.00% | 100.00% / 100.00% / 100.00% | 100.00% | 100.00% | 100.00% | 0.00% | n/a |

## Generalization Gap

D4J exact structural accuracy minus external exact structural accuracy: **0.00 percentage points**. Descriptive only; the gap can reflect differences in dataset size, project mix, trace completeness, and supported-format composition.

## Failure Examples

Total mismatches: 0

No golden mismatches or panics.
