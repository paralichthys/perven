use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    panic::{AssertUnwindSafe, catch_unwind},
    path::{Component, Path, PathBuf},
    process::Command,
};

use serde::{Deserialize, Serialize};

use perven::{
    model::{Exception, SourceLocation, StackFrame, StackTrace},
    parser::{self, ParseError},
};

const PROJECT_ROOT: &str = env!("CARGO_MANIFEST_DIR");
#[derive(Debug, Deserialize)]
struct DatasetManifest {
    schema_version: u32,
    dataset_version: String,
    defects4j_source_revision: String,
    cases: Vec<CaseDefinition>,
}

#[derive(Debug, Clone, Deserialize)]
struct CaseDefinition {
    id: String,
    dataset: String,
    project: String,
    source_id: String,
    group_id: String,
    origin: String,
    source_ref: Option<String>,
    source_lines: Option<String>,
    completeness: Option<String>,
    validity: String,
    features: Vec<String>,
    input_path: String,
    expected_path: String,
    mutation: Option<MutationDefinition>,
}

#[derive(Debug, Clone, Deserialize)]
struct MutationDefinition {
    base_case_id: String,
    operation: String,
}

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, Eq)]
#[serde(tag = "outcome", rename_all = "snake_case")]
enum GoldenOutcome {
    Parsed {
        stack_trace: StackTrace,
    },
    Error {
        error_kind: String,
        line_number: Option<usize>,
    },
}

#[derive(Debug)]
struct LoadedCase {
    definition: CaseDefinition,
    input: String,
    expected: GoldenOutcome,
}

#[derive(Debug, Clone)]
enum ActualOutcome {
    Parsed(StackTrace),
    Error {
        error_kind: String,
        line_number: Option<usize>,
        message: String,
    },
    Panic,
}

#[derive(Debug, Default)]
struct ModelCounts {
    exception_correct: usize,
    exception_expected: usize,
    exception_actual: usize,
    frame_true_positive: usize,
    frame_expected: usize,
    frame_actual: usize,
    source_correct: usize,
    source_total: usize,
    cause_correct: usize,
    cause_expected: usize,
    cause_actual: usize,
    suppressed_correct: usize,
    suppressed_expected: usize,
    suppressed_actual: usize,
}

impl ModelCounts {
    fn add(&mut self, expected: &StackTrace, actual: Option<&StackTrace>) {
        let expected_nodes = exception_nodes(&expected.exception);
        let actual_nodes = actual
            .map(|trace| exception_nodes(&trace.exception))
            .unwrap_or_default();
        self.exception_expected += expected_nodes.len();
        self.exception_actual += actual_nodes.len();
        self.exception_correct += expected_nodes
            .iter()
            .filter(|(path, value)| actual_nodes.get(*path) == Some(*value))
            .count();

        let expected_frames = frame_counts(&expected.exception);
        let actual_frames = actual
            .map(|trace| frame_counts(&trace.exception))
            .unwrap_or_default();
        self.frame_expected += expected_frames.values().sum::<usize>();
        self.frame_actual += actual_frames.values().sum::<usize>();
        self.frame_true_positive += expected_frames
            .iter()
            .map(|(frame, count)| count.min(actual_frames.get(frame).unwrap_or(&0)))
            .sum::<usize>();

        let expected_by_path = frames_by_path(&expected.exception);
        let actual_by_path = actual
            .map(|trace| frames_by_path(&trace.exception))
            .unwrap_or_default();
        let paths: BTreeSet<_> = expected_by_path
            .keys()
            .chain(actual_by_path.keys())
            .collect();
        for path in paths {
            let expected_frames = expected_by_path.get(path).map(Vec::as_slice).unwrap_or(&[]);
            let actual_frames = actual_by_path.get(path).map(Vec::as_slice).unwrap_or(&[]);
            let length = expected_frames.len().max(actual_frames.len());
            self.source_total += length;
            self.source_correct += expected_frames
                .iter()
                .zip(actual_frames)
                .filter(|(expected, actual)| {
                    expected.class_name == actual.class_name
                        && expected.method_name == actual.method_name
                        && expected.source == actual.source
                })
                .count();
        }

        let expected_causes = cause_edges(&expected.exception);
        let actual_causes = actual
            .map(|trace| cause_edges(&trace.exception))
            .unwrap_or_default();
        self.cause_expected += expected_causes.len();
        self.cause_actual += actual_causes.len();
        self.cause_correct += expected_causes.intersection(&actual_causes).count();

        let expected_suppressed = suppressed_edges(&expected.exception);
        let actual_suppressed = actual
            .map(|trace| suppressed_edges(&trace.exception))
            .unwrap_or_default();
        self.suppressed_expected += expected_suppressed.len();
        self.suppressed_actual += actual_suppressed.len();
        self.suppressed_correct += expected_suppressed.intersection(&actual_suppressed).count();
    }
}

#[derive(Debug, Default)]
struct Accumulator {
    cases: usize,
    model_cases: usize,
    supported_valid_cases: usize,
    parse_successes: usize,
    exact_structures: usize,
    expected_error_cases: usize,
    matching_errors: usize,
    panics: usize,
    model: ModelCounts,
}

impl Accumulator {
    fn observe(&mut self, case: &LoadedCase, actual: &ActualOutcome) {
        self.cases += 1;
        if matches!(actual, ActualOutcome::Panic) {
            self.panics += 1;
        }

        match (&case.expected, actual) {
            (GoldenOutcome::Parsed { stack_trace }, ActualOutcome::Parsed(actual_trace)) => {
                self.model_cases += 1;
                if case.definition.validity == "valid_supported" {
                    self.supported_valid_cases += 1;
                    self.parse_successes += 1;
                    self.exact_structures += usize::from(stack_trace == actual_trace);
                }
                self.model.add(stack_trace, Some(actual_trace));
            }
            (GoldenOutcome::Parsed { stack_trace }, _) => {
                self.model_cases += 1;
                if case.definition.validity == "valid_supported" {
                    self.supported_valid_cases += 1;
                }
                self.model.add(stack_trace, None);
            }
            (GoldenOutcome::Error { .. }, _) => {
                self.expected_error_cases += 1;
                if expected_matches(&case.expected, actual) {
                    self.matching_errors += 1;
                }
            }
        }
    }

    fn metrics(&self) -> Metrics {
        Metrics {
            cases: self.cases,
            valid_supported_cases: self.supported_valid_cases,
            parse_success_rate: ratio(self.parse_successes, self.supported_valid_cases),
            exact_structural_accuracy: ratio(self.exact_structures, self.supported_valid_cases),
            exception_extraction_accuracy: symmetric_accuracy(
                self.model.exception_correct,
                self.model.exception_expected,
                self.model.exception_actual,
            ),
            stack_frame_precision: if self.model_cases > 0 {
                precision(
                    self.model.frame_true_positive,
                    self.model.frame_expected,
                    self.model.frame_actual,
                )
            } else {
                None
            },
            stack_frame_recall: if self.model_cases > 0 {
                recall(
                    self.model.frame_true_positive,
                    self.model.frame_expected,
                    self.model.frame_actual,
                )
            } else {
                None
            },
            stack_frame_f1: if self.model_cases > 0 {
                f1(
                    self.model.frame_true_positive,
                    self.model.frame_expected,
                    self.model.frame_actual,
                )
            } else {
                None
            },
            source_location_accuracy: ratio(self.model.source_correct, self.model.source_total),
            cause_chain_accuracy: symmetric_accuracy(
                self.model.cause_correct,
                self.model.cause_expected,
                self.model.cause_actual,
            ),
            suppressed_exception_accuracy: symmetric_accuracy(
                self.model.suppressed_correct,
                self.model.suppressed_expected,
                self.model.suppressed_actual,
            ),
            expected_error_cases: self.expected_error_cases,
            expected_error_match_rate: ratio(self.matching_errors, self.expected_error_cases),
            panic_rate: ratio(self.panics, self.cases),
        }
    }
}

#[derive(Debug, Serialize)]
struct Metrics {
    cases: usize,
    valid_supported_cases: usize,
    parse_success_rate: Option<f64>,
    exact_structural_accuracy: Option<f64>,
    exception_extraction_accuracy: Option<f64>,
    stack_frame_precision: Option<f64>,
    stack_frame_recall: Option<f64>,
    stack_frame_f1: Option<f64>,
    source_location_accuracy: Option<f64>,
    cause_chain_accuracy: Option<f64>,
    suppressed_exception_accuracy: Option<f64>,
    expected_error_cases: usize,
    expected_error_match_rate: Option<f64>,
    panic_rate: Option<f64>,
}

#[derive(Debug, Serialize)]
struct DatasetSlice {
    cases: usize,
    groups: usize,
    valid_supported: usize,
    valid_unsupported: usize,
    malformed: usize,
    projects: usize,
}

#[derive(Debug, Serialize)]
struct FailureExample {
    case_id: String,
    dataset: String,
    project: String,
    origin: String,
    source_ref: Option<String>,
    source_lines: Option<String>,
    completeness: Option<String>,
    expected: String,
    actual: String,
    details: String,
}

#[derive(Debug, Serialize)]
struct GeneralizationGap {
    defects4j_exact_accuracy: Option<f64>,
    external_exact_accuracy: Option<f64>,
    percentage_points: Option<f64>,
    note: String,
}

#[derive(Debug, Serialize)]
struct EvaluationReport {
    schema_version: u32,
    dataset_version: String,
    dataset_digest_fnv1a64: String,
    parser_fingerprint_fnv1a64: String,
    evaluator_fingerprint_fnv1a64: String,
    parser_git_revision: Option<String>,
    rustc_version: Option<String>,
    defects4j_source_revision: String,
    overall: Metrics,
    by_dataset: BTreeMap<String, Metrics>,
    by_project: BTreeMap<String, Metrics>,
    by_feature: BTreeMap<String, Metrics>,
    dataset_statistics: BTreeMap<String, DatasetSlice>,
    generalization_gap: GeneralizationGap,
    failure_count: usize,
    failures: Vec<FailureExample>,
}

struct LoadedDataset {
    version: String,
    defects4j_source_revision: String,
    manifest_bytes: Vec<u8>,
    root: PathBuf,
    cases: Vec<LoadedCase>,
}

pub(super) fn run(manifest_path: &Path, output_dir: &Path) -> Result<usize, String> {
    let dataset = load_dataset(manifest_path)?;
    let report = evaluate(&dataset)?;
    fs::create_dir_all(output_dir)
        .map_err(|error| format!("could not create {}: {error}", output_dir.display()))?;
    let json_path = output_dir.join("evaluation.json");
    let markdown_path = output_dir.join("evaluation.md");
    let json = serde_json::to_string_pretty(&report)
        .map_err(|error| format!("could not serialize report: {error}"))?;
    fs::write(&json_path, format!("{json}\n"))
        .map_err(|error| format!("could not write {}: {error}", json_path.display()))?;
    fs::write(&markdown_path, render_markdown(&report))
        .map_err(|error| format!("could not write {}: {error}", markdown_path.display()))?;
    Ok(report.failure_count)
}

fn load_dataset(manifest_path: &Path) -> Result<LoadedDataset, String> {
    let manifest_path = if manifest_path.is_absolute() {
        manifest_path.to_owned()
    } else {
        Path::new(PROJECT_ROOT).join(manifest_path)
    };
    let manifest_bytes = fs::read(&manifest_path)
        .map_err(|error| format!("could not read {}: {error}", manifest_path.display()))?;
    let manifest: DatasetManifest = serde_json::from_slice(&manifest_bytes)
        .map_err(|error| format!("invalid manifest {}: {error}", manifest_path.display()))?;
    if manifest.schema_version != 1 || manifest.dataset_version.trim().is_empty() {
        return Err("unsupported manifest schema or empty dataset version".to_owned());
    }

    let root = manifest_path
        .parent()
        .ok_or_else(|| "manifest path has no parent directory".to_owned())?
        .to_owned();
    validate_split_assignments(&manifest.cases)?;

    let mut definitions = BTreeMap::new();
    for definition in &manifest.cases {
        if definitions
            .insert(definition.id.as_str(), definition)
            .is_some()
        {
            return Err(format!("duplicate case id: {}", definition.id));
        }
        if !matches!(
            definition.validity.as_str(),
            "valid_supported" | "valid_unsupported" | "malformed"
        ) {
            return Err(format!(
                "case {} has unknown validity label {}",
                definition.id, definition.validity
            ));
        }
    }

    let mut cases = Vec::with_capacity(manifest.cases.len());
    for definition in manifest.cases {
        let input_path = resolve_dataset_path(&root, &definition.input_path)?;
        let expected_path = resolve_dataset_path(&root, &definition.expected_path)?;
        let input = fs::read_to_string(&input_path)
            .map_err(|error| format!("could not read {}: {error}", input_path.display()))?;
        let expected_bytes = fs::read(&expected_path)
            .map_err(|error| format!("could not read {}: {error}", expected_path.display()))?;
        let expected: GoldenOutcome = serde_json::from_slice(&expected_bytes)
            .map_err(|error| format!("invalid golden {}: {error}", expected_path.display()))?;

        match (&definition.validity[..], &expected) {
            ("valid_supported", GoldenOutcome::Parsed { .. })
            | ("valid_unsupported", GoldenOutcome::Error { .. })
            | ("malformed", GoldenOutcome::Error { .. }) => {}
            _ => {
                return Err(format!(
                    "case {} validity label does not match its expected outcome",
                    definition.id
                ));
            }
        }

        cases.push(LoadedCase {
            definition,
            input,
            expected,
        });
    }

    validate_mutations(&cases)?;
    Ok(LoadedDataset {
        version: manifest.dataset_version,
        defects4j_source_revision: manifest.defects4j_source_revision,
        manifest_bytes,
        root,
        cases,
    })
}

fn resolve_dataset_path(root: &Path, relative: &str) -> Result<PathBuf, String> {
    let path = Path::new(relative);
    if path.is_absolute()
        || path
            .components()
            .any(|component| !matches!(component, Component::Normal(_)))
    {
        return Err(format!(
            "dataset path must be relative and contained: {relative}"
        ));
    }
    Ok(root.join(path))
}

fn validate_split_assignments(cases: &[CaseDefinition]) -> Result<(), String> {
    let mut source_splits = BTreeMap::new();
    let mut group_splits = BTreeMap::new();
    for case in cases {
        for (key, value, kind) in [
            (&mut source_splits, &case.source_id, "source"),
            (&mut group_splits, &case.group_id, "group"),
        ] {
            if let Some(previous) = key.insert(value.clone(), case.dataset.clone())
                && previous != case.dataset
            {
                return Err(format!(
                    "{kind} {value} appears in both {previous} and {}",
                    case.dataset
                ));
            }
        }
    }

    let cases_by_id: BTreeMap<_, _> = cases.iter().map(|case| (case.id.as_str(), case)).collect();
    for case in cases {
        if let Some(mutation) = &case.mutation {
            let Some(base) = cases_by_id.get(mutation.base_case_id.as_str()) else {
                return Err(format!(
                    "mutation {} references missing base {}",
                    case.id, mutation.base_case_id
                ));
            };
            if case.dataset != base.dataset || case.source_id != base.source_id {
                return Err(format!(
                    "mutation {} is separated from its base {}",
                    case.id, base.id
                ));
            }
        }
    }
    Ok(())
}

fn validate_mutations(cases: &[LoadedCase]) -> Result<(), String> {
    let by_id: BTreeMap<_, _> = cases
        .iter()
        .map(|case| (case.definition.id.as_str(), case))
        .collect();
    for case in cases {
        let Some(mutation) = &case.definition.mutation else {
            continue;
        };
        let base = by_id
            .get(mutation.base_case_id.as_str())
            .ok_or_else(|| format!("missing mutation base {}", mutation.base_case_id))?;
        let generated = apply_mutation(&base.input, &base.expected, &mutation.operation)
            .map_err(|error| format!("mutation {}: {error}", case.definition.id))?;
        if generated.0 != case.input || generated.1 != case.expected {
            return Err(format!(
                "mutation {} differs from its checked-in input or expected output",
                case.definition.id
            ));
        }
    }
    Ok(())
}

fn apply_mutation(
    base_input: &str,
    base_expected: &GoldenOutcome,
    operation: &str,
) -> Result<(String, GoldenOutcome), String> {
    let GoldenOutcome::Parsed { stack_trace } = base_expected else {
        return Err("mutation base must have a parsed golden".to_owned());
    };
    let mut input = base_input.to_owned();
    let mut expected = stack_trace.clone();
    match operation {
        "line_number_change" => {
            input = replace_once(&input, "Service.java:12", "Service.java:120")?;
            set_first_frame_source(
                &mut expected,
                SourceLocation::File {
                    file_name: "Service.java".to_owned(),
                    line_number: Some(120),
                },
            )?;
        }
        "source_without_line" => {
            input = replace_once(&input, "Service.java:12", "Service.java")?;
            set_first_frame_source(
                &mut expected,
                SourceLocation::File {
                    file_name: "Service.java".to_owned(),
                    line_number: None,
                },
            )?;
        }
        "unknown_source" => {
            input = replace_once(&input, "Service.java:12", "Unknown Source")?;
            set_first_frame_source(&mut expected, SourceLocation::Unknown)?;
        }
        "native_method" => {
            input = replace_once(&input, "Service.java:12", "Native Method")?;
            set_first_frame_source(&mut expected, SourceLocation::Native)?;
        }
        "nested_cause" => {
            input.push_str(
                "Caused by: java.lang.IllegalStateException: retry failed\n\
                 \tat example.Retry.run(Retry.java:21)\n",
            );
            let deepest = deepest_cause(&mut expected.exception)?;
            deepest.cause = Some(Box::new(Exception {
                exception_type: "java.lang.IllegalStateException".to_owned(),
                message: Some("retry failed".to_owned()),
                frames: vec![StackFrame {
                    class_name: "example.Retry".to_owned(),
                    method_name: "run".to_owned(),
                    source: SourceLocation::File {
                        file_name: "Retry.java".to_owned(),
                        line_number: Some(21),
                    },
                }],
                frames_omitted: 0,
                cause: None,
                suppressed: Vec::new(),
            }));
        }
        "add_suppressed" => {
            input = replace_once(
                &input,
                "Caused by: java.lang.IllegalArgumentException: invalid request",
                "\tSuppressed: java.io.IOException: rollback failed\n\
                 \t\tat example.Resource.rollback(Resource.java:30)\n\
                 Caused by: java.lang.IllegalArgumentException: invalid request",
            )?;
            expected.exception.suppressed.push(Exception {
                exception_type: "java.io.IOException".to_owned(),
                message: Some("rollback failed".to_owned()),
                frames: vec![StackFrame {
                    class_name: "example.Resource".to_owned(),
                    method_name: "rollback".to_owned(),
                    source: SourceLocation::File {
                        file_name: "Resource.java".to_owned(),
                        line_number: Some(30),
                    },
                }],
                frames_omitted: 0,
                cause: None,
                suppressed: Vec::new(),
            });
        }
        "change_abbreviated_count" => {
            input = replace_once(&input, "... 1 more", "... 2 more")?;
            let cause = expected
                .exception
                .cause
                .as_deref_mut()
                .ok_or_else(|| "mutation base has no cause".to_owned())?;
            cause.frames_omitted = 2;
        }
        "missing_frame_component" => {
            input = replace_once(
                &input,
                "java.base/sun.nio.ch.Net.connect0(Native Method)",
                "java.base/sun.nio.ch.Net.connect0",
            )?;
            return Ok((
                input,
                GoldenOutcome::Error {
                    error_kind: "InvalidFrame".to_owned(),
                    line_number: Some(10),
                },
            ));
        }
        "empty_source_component" => {
            input = replace_once(
                &input,
                "java.base/sun.nio.ch.Net.connect0(Native Method)",
                "java.base/sun.nio.ch.Net.connect0()",
            )?;
            return Ok((
                input,
                GoldenOutcome::Error {
                    error_kind: "InvalidFrame".to_owned(),
                    line_number: Some(10),
                },
            ));
        }
        _ => return Err(format!("unknown mutation operation: {operation}")),
    }
    Ok((
        input,
        GoldenOutcome::Parsed {
            stack_trace: expected,
        },
    ))
}

fn replace_once(input: &str, from: &str, to: &str) -> Result<String, String> {
    if !input.contains(from) {
        return Err(format!("base trace does not contain {from:?}"));
    }
    Ok(input.replacen(from, to, 1))
}

fn set_first_frame_source(trace: &mut StackTrace, source: SourceLocation) -> Result<(), String> {
    let frame = trace
        .exception
        .frames
        .first_mut()
        .ok_or_else(|| "mutation base has no root frame".to_owned())?;
    frame.source = source;
    Ok(())
}

fn deepest_cause(exception: &mut Exception) -> Result<&mut Exception, String> {
    let Some(cause) = exception.cause.as_deref_mut() else {
        return Err("mutation base has no cause".to_owned());
    };
    if cause.cause.is_some() {
        deepest_cause(cause)
    } else {
        Ok(cause)
    }
}

fn evaluate(dataset: &LoadedDataset) -> Result<EvaluationReport, String> {
    let mut overall = Accumulator::default();
    let mut by_dataset: BTreeMap<String, Accumulator> = BTreeMap::new();
    let mut by_project: BTreeMap<String, Accumulator> = BTreeMap::new();
    let mut by_feature: BTreeMap<String, Accumulator> = BTreeMap::new();
    let mut statistics: BTreeMap<String, DatasetSlice> = BTreeMap::new();
    let mut d4j = Accumulator::default();
    let mut failures = Vec::new();

    for case in &dataset.cases {
        let actual = match catch_unwind(AssertUnwindSafe(|| parser::parse(&case.input))) {
            Ok(Ok(trace)) => ActualOutcome::Parsed(trace),
            Ok(Err(error)) => {
                let (error_kind, line_number) = parse_error_details(&error);
                ActualOutcome::Error {
                    error_kind: error_kind.to_owned(),
                    line_number,
                    message: error.to_string(),
                }
            }
            Err(_) => ActualOutcome::Panic,
        };

        overall.observe(case, &actual);
        by_dataset
            .entry(case.definition.dataset.clone())
            .or_default()
            .observe(case, &actual);
        by_project
            .entry(format!(
                "{}/{}",
                case.definition.dataset, case.definition.project
            ))
            .or_default()
            .observe(case, &actual);
        for feature in &case.definition.features {
            by_feature
                .entry(feature.clone())
                .or_default()
                .observe(case, &actual);
        }
        if case.definition.dataset.starts_with("defects4j-") {
            d4j.observe(case, &actual);
        }

        let slice = statistics
            .entry(case.definition.dataset.clone())
            .or_insert_with(|| DatasetSlice {
                cases: 0,
                groups: 0,
                valid_supported: 0,
                valid_unsupported: 0,
                malformed: 0,
                projects: 0,
            });
        slice.cases += 1;
        match case.definition.validity.as_str() {
            "valid_supported" => slice.valid_supported += 1,
            "valid_unsupported" => slice.valid_unsupported += 1,
            "malformed" => slice.malformed += 1,
            _ => unreachable!("manifest validity was checked"),
        }

        if !expected_matches(&case.expected, &actual) {
            failures.push(failure_example(case, &actual));
        }
    }

    let project_names: BTreeMap<_, BTreeSet<_>> = dataset.cases.iter().fold(
        BTreeMap::<String, BTreeSet<String>>::new(),
        |mut names, case| {
            names
                .entry(case.definition.dataset.clone())
                .or_default()
                .insert(case.definition.project.clone());
            names
        },
    );
    let group_names: BTreeMap<_, BTreeSet<_>> = dataset.cases.iter().fold(
        BTreeMap::<String, BTreeSet<String>>::new(),
        |mut names, case| {
            names
                .entry(case.definition.dataset.clone())
                .or_default()
                .insert(case.definition.group_id.clone());
            names
        },
    );
    for (dataset_name, slice) in &mut statistics {
        slice.projects = project_names.get(dataset_name).map_or(0, BTreeSet::len);
        slice.groups = group_names.get(dataset_name).map_or(0, BTreeSet::len);
    }

    let d4j_metrics = d4j.metrics();
    let external_metrics = by_dataset
        .get("external-projects")
        .map(Accumulator::metrics);
    let d4j_accuracy = d4j_metrics.exact_structural_accuracy;
    let external_accuracy = external_metrics
        .as_ref()
        .and_then(|metrics| metrics.exact_structural_accuracy);
    let gap = d4j_accuracy
        .zip(external_accuracy)
        .map(|(d4j_score, external_score)| (d4j_score - external_score) * 100.0);

    Ok(EvaluationReport {
        schema_version: 1,
        dataset_version: dataset.version.clone(),
        dataset_digest_fnv1a64: dataset_digest(dataset)?,
        parser_fingerprint_fnv1a64: parser_fingerprint()?,
        evaluator_fingerprint_fnv1a64: evaluator_fingerprint()?,
        parser_git_revision: git_revision(),
        rustc_version: command_version("rustc"),
        defects4j_source_revision: dataset.defects4j_source_revision.clone(),
        overall: overall.metrics(),
        by_dataset: by_dataset
            .into_iter()
            .map(|(key, value)| (key, value.metrics()))
            .collect(),
        by_project: by_project
            .into_iter()
            .map(|(key, value)| (key, value.metrics()))
            .collect(),
        by_feature: by_feature
            .into_iter()
            .map(|(key, value)| (key, value.metrics()))
            .collect(),
        dataset_statistics: statistics,
        generalization_gap: GeneralizationGap {
            defects4j_exact_accuracy: d4j_accuracy,
            external_exact_accuracy: external_accuracy,
            percentage_points: gap,
            note: "Descriptive only; the gap can reflect differences in dataset size, project mix, trace completeness, and supported-format composition.".to_owned(),
        },
        failure_count: failures.len(),
        failures,
    })
}

fn expected_matches(expected: &GoldenOutcome, actual: &ActualOutcome) -> bool {
    match (expected, actual) {
        (GoldenOutcome::Parsed { stack_trace }, ActualOutcome::Parsed(actual)) => {
            stack_trace == actual
        }
        (
            GoldenOutcome::Error {
                error_kind: expected_kind,
                line_number: expected_line,
            },
            ActualOutcome::Error {
                error_kind: actual_kind,
                line_number: actual_line,
                ..
            },
        ) => expected_kind == actual_kind && expected_line == actual_line,
        _ => false,
    }
}

fn parse_error_details(error: &ParseError) -> (&'static str, Option<usize>) {
    match error {
        ParseError::EmptyInput => ("EmptyInput", None),
        ParseError::InvalidHeader { line_number, .. } => ("InvalidHeader", Some(*line_number)),
        ParseError::InvalidFrame { line_number, .. } => ("InvalidFrame", Some(*line_number)),
        ParseError::UnexpectedLine { line_number, .. } => ("UnexpectedLine", Some(*line_number)),
    }
}

fn failure_example(case: &LoadedCase, actual: &ActualOutcome) -> FailureExample {
    let expected = match &case.expected {
        GoldenOutcome::Parsed { stack_trace } => format!("parsed: {}", summarize(stack_trace)),
        GoldenOutcome::Error {
            error_kind,
            line_number,
        } => format!("error {error_kind} at {line_number:?}"),
    };
    let (actual, details) = match actual {
        ActualOutcome::Parsed(stack_trace) => ("parsed".to_owned(), summarize(stack_trace)),
        ActualOutcome::Error {
            error_kind,
            line_number,
            message,
        } => (
            format!("error {error_kind} at {line_number:?}"),
            message.clone(),
        ),
        ActualOutcome::Panic => ("panic".to_owned(), "parser panicked".to_owned()),
    };
    FailureExample {
        case_id: case.definition.id.clone(),
        dataset: case.definition.dataset.clone(),
        project: case.definition.project.clone(),
        origin: case.definition.origin.clone(),
        source_ref: case.definition.source_ref.clone(),
        source_lines: case.definition.source_lines.clone(),
        completeness: case.definition.completeness.clone(),
        expected,
        actual,
        details,
    }
}

fn summarize(trace: &StackTrace) -> String {
    let mut nodes = 0;
    let mut frames = 0;
    count_tree(&trace.exception, &mut nodes, &mut frames);
    format!(
        "root={} message={:?} exception_nodes={nodes} frames={frames}",
        trace.exception.exception_type, trace.exception.message
    )
}

fn count_tree(exception: &Exception, nodes: &mut usize, frames: &mut usize) {
    *nodes += 1;
    *frames += exception.frames.len();
    if let Some(cause) = &exception.cause {
        count_tree(cause, nodes, frames);
    }
    for suppressed in &exception.suppressed {
        count_tree(suppressed, nodes, frames);
    }
}

fn exception_nodes(exception: &Exception) -> BTreeMap<String, (String, Option<String>)> {
    fn visit(
        exception: &Exception,
        path: String,
        nodes: &mut BTreeMap<String, (String, Option<String>)>,
    ) {
        nodes.insert(
            path.clone(),
            (exception.exception_type.clone(), exception.message.clone()),
        );
        if let Some(cause) = &exception.cause {
            visit(cause, format!("{path}.cause"), nodes);
        }
        for (index, suppressed) in exception.suppressed.iter().enumerate() {
            visit(suppressed, format!("{path}.suppressed[{index}]"), nodes);
        }
    }
    let mut nodes = BTreeMap::new();
    visit(exception, "root".to_owned(), &mut nodes);
    nodes
}

type FrameKey = (String, String, String, String);

fn frame_key(path: &str, frame: &StackFrame) -> FrameKey {
    let source = match &frame.source {
        SourceLocation::File {
            file_name,
            line_number,
        } => format!("File:{file_name}:{line_number:?}"),
        SourceLocation::Native => "Native".to_owned(),
        SourceLocation::Unknown => "Unknown".to_owned(),
    };
    (
        path.to_owned(),
        frame.class_name.clone(),
        frame.method_name.clone(),
        source,
    )
}

fn frame_counts(exception: &Exception) -> BTreeMap<FrameKey, usize> {
    fn visit(exception: &Exception, path: String, counts: &mut BTreeMap<FrameKey, usize>) {
        for frame in &exception.frames {
            *counts.entry(frame_key(&path, frame)).or_default() += 1;
        }
        if let Some(cause) = &exception.cause {
            visit(cause, format!("{path}.cause"), counts);
        }
        for (index, suppressed) in exception.suppressed.iter().enumerate() {
            visit(suppressed, format!("{path}.suppressed[{index}]"), counts);
        }
    }
    let mut counts = BTreeMap::new();
    visit(exception, "root".to_owned(), &mut counts);
    counts
}

fn frames_by_path(exception: &Exception) -> BTreeMap<String, Vec<StackFrame>> {
    fn visit(exception: &Exception, path: String, result: &mut BTreeMap<String, Vec<StackFrame>>) {
        result.insert(path.clone(), exception.frames.clone());
        if let Some(cause) = &exception.cause {
            visit(cause, format!("{path}.cause"), result);
        }
        for (index, suppressed) in exception.suppressed.iter().enumerate() {
            visit(suppressed, format!("{path}.suppressed[{index}]"), result);
        }
    }
    let mut result = BTreeMap::new();
    visit(exception, "root".to_owned(), &mut result);
    result
}

type RelationKey = (String, String, Option<String>);

fn cause_edges(exception: &Exception) -> BTreeSet<RelationKey> {
    fn visit(exception: &Exception, path: String, edges: &mut BTreeSet<RelationKey>) {
        if let Some(cause) = &exception.cause {
            edges.insert((
                format!("{path}.cause"),
                cause.exception_type.clone(),
                cause.message.clone(),
            ));
            visit(cause, format!("{path}.cause"), edges);
        }
        for (index, suppressed) in exception.suppressed.iter().enumerate() {
            visit(suppressed, format!("{path}.suppressed[{index}]"), edges);
        }
    }
    let mut edges = BTreeSet::new();
    visit(exception, "root".to_owned(), &mut edges);
    edges
}

fn suppressed_edges(exception: &Exception) -> BTreeSet<RelationKey> {
    fn visit(exception: &Exception, path: String, edges: &mut BTreeSet<RelationKey>) {
        for (index, suppressed) in exception.suppressed.iter().enumerate() {
            let child_path = format!("{path}.suppressed[{index}]");
            edges.insert((
                child_path.clone(),
                suppressed.exception_type.clone(),
                suppressed.message.clone(),
            ));
            visit(suppressed, child_path, edges);
        }
        if let Some(cause) = &exception.cause {
            visit(cause, format!("{path}.cause"), edges);
        }
    }
    let mut edges = BTreeSet::new();
    visit(exception, "root".to_owned(), &mut edges);
    edges
}

fn ratio(numerator: usize, denominator: usize) -> Option<f64> {
    (denominator > 0).then_some(numerator as f64 / denominator as f64)
}

fn symmetric_accuracy(correct: usize, expected: usize, actual: usize) -> Option<f64> {
    ratio(correct, expected.max(actual))
}

fn precision(correct: usize, expected: usize, actual: usize) -> Option<f64> {
    match (expected, actual) {
        (0, 0) => Some(1.0),
        (_, 0) => Some(0.0),
        _ => ratio(correct, actual),
    }
}

fn recall(correct: usize, expected: usize, actual: usize) -> Option<f64> {
    match (expected, actual) {
        (0, 0) => Some(1.0),
        (0, _) => Some(0.0),
        _ => ratio(correct, expected),
    }
}

fn f1(correct: usize, expected: usize, actual: usize) -> Option<f64> {
    let p = precision(correct, expected, actual)?;
    let r = recall(correct, expected, actual)?;
    Some(if p + r == 0.0 {
        0.0
    } else {
        2.0 * p * r / (p + r)
    })
}

fn dataset_digest(dataset: &LoadedDataset) -> Result<String, String> {
    let mut hash = 0xcbf29ce484222325_u64;
    hash_bytes(&mut hash, &dataset.manifest_bytes);
    for case in &dataset.cases {
        hash_bytes(&mut hash, case.definition.id.as_bytes());
        hash_bytes(&mut hash, case.input.as_bytes());
        let expected_path = dataset.root.join(&case.definition.expected_path);
        let expected = fs::read(&expected_path)
            .map_err(|error| format!("could not hash {}: {error}", expected_path.display()))?;
        hash_bytes(&mut hash, &expected);
    }
    Ok(format!("{hash:016x}"))
}

fn parser_fingerprint() -> Result<String, String> {
    let mut hash = 0xcbf29ce484222325_u64;
    for relative in ["src/parser.rs", "src/model.rs"] {
        let path = Path::new(PROJECT_ROOT).join(relative);
        let bytes = fs::read(&path)
            .map_err(|error| format!("could not fingerprint {}: {error}", path.display()))?;
        hash_bytes(&mut hash, &bytes);
    }
    Ok(format!("{hash:016x}"))
}

fn evaluator_fingerprint() -> Result<String, String> {
    let mut hash = 0xcbf29ce484222325_u64;
    for relative in ["src/evaluation.rs", "src/bin/perven-evaluate.rs"] {
        let path = Path::new(PROJECT_ROOT).join(relative);
        let bytes = fs::read(&path)
            .map_err(|error| format!("could not fingerprint {}: {error}", path.display()))?;
        hash_bytes(&mut hash, &bytes);
    }
    Ok(format!("{hash:016x}"))
}

fn hash_bytes(hash: &mut u64, bytes: &[u8]) {
    for byte in (bytes.len() as u64).to_le_bytes().iter().chain(bytes) {
        *hash ^= u64::from(*byte);
        *hash = hash.wrapping_mul(0x100000001b3);
    }
}

fn git_revision() -> Option<String> {
    let output = Command::new("git")
        .args(["rev-parse", "--short", "HEAD"])
        .current_dir(PROJECT_ROOT)
        .output()
        .ok()?;
    output
        .status
        .success()
        .then(|| String::from_utf8_lossy(&output.stdout).trim().to_owned())
}

fn command_version(command: &str) -> Option<String> {
    let output = Command::new(command).arg("--version").output().ok()?;
    output
        .status
        .success()
        .then(|| String::from_utf8_lossy(&output.stdout).trim().to_owned())
}

fn render_markdown(report: &EvaluationReport) -> String {
    let mut markdown = String::new();
    markdown.push_str("# Perven Parser Evaluation\n\n");
    markdown.push_str(&format!(
        "- Dataset version: `{}`\n- Dataset FNV-1a64: `{}`\n- Parser fingerprint FNV-1a64: `{}`\n- Evaluator fingerprint FNV-1a64: `{}`\n- Parser Git revision: `{}`\n- Rust compiler: `{}`\n- Defects4J source revision: `{}`\n\n",
        report.dataset_version,
        report.dataset_digest_fnv1a64,
        report.parser_fingerprint_fnv1a64,
        report.evaluator_fingerprint_fnv1a64,
        report.parser_git_revision.as_deref().unwrap_or("unknown"),
        report.rustc_version.as_deref().unwrap_or("unknown"),
        report.defects4j_source_revision,
    ));
    markdown.push_str("## Dataset Statistics\n\n");
    markdown.push_str("| Dataset | Cases | Groups | Supported valid | Unsupported valid | Malformed | Projects |\n|---|---:|---:|---:|---:|---:|---:|\n");
    for (dataset, stats) in &report.dataset_statistics {
        markdown.push_str(&format!(
            "| {dataset} | {} | {} | {} | {} | {} | {} |\n",
            stats.cases,
            stats.groups,
            stats.valid_supported,
            stats.valid_unsupported,
            stats.malformed,
            stats.projects,
        ));
    }
    markdown.push_str("\n## Overall Metrics\n\n");
    append_metrics_table(&mut markdown, [("overall", &report.overall)]);
    markdown.push_str("\n## Per-dataset Results\n\n");
    append_metrics_table(
        &mut markdown,
        report
            .by_dataset
            .iter()
            .map(|(key, value)| (key.as_str(), value)),
    );
    markdown.push_str("\n## Per-project Results\n\n");
    append_metrics_table(
        &mut markdown,
        report
            .by_project
            .iter()
            .map(|(key, value)| (key.as_str(), value)),
    );
    markdown.push_str("\n## Per-feature Results\n\n");
    append_metrics_table(
        &mut markdown,
        report
            .by_feature
            .iter()
            .map(|(key, value)| (key.as_str(), value)),
    );
    markdown.push_str("\n## Generalization Gap\n\n");
    match report.generalization_gap.percentage_points {
        Some(gap) => markdown.push_str(&format!(
            "D4J exact structural accuracy minus external exact structural accuracy: **{gap:.2} percentage points**. {}\n\n",
            report.generalization_gap.note
        )),
        None => markdown.push_str(&format!(
            "Not calculated because one dataset has no valid supported gold cases. {}\n\n",
            report.generalization_gap.note
        )),
    }
    markdown.push_str("## Failure Examples\n\n");
    markdown.push_str(&format!("Total mismatches: {}\n\n", report.failure_count));
    if report.failures.is_empty() {
        markdown.push_str("No golden mismatches or panics.\n");
    } else {
        for failure in &report.failures {
            markdown.push_str(&format!(
                "- `{}` ({}/{}) expected **{}**, got **{}**: {}. Origin: {}. Source: {} {} ({})\n",
                failure.case_id,
                failure.dataset,
                failure.project,
                failure.expected,
                failure.actual,
                failure.details.replace('\n', " "),
                failure.origin,
                failure.source_ref.as_deref().unwrap_or("not provided"),
                failure.source_lines.as_deref().unwrap_or(""),
                failure
                    .completeness
                    .as_deref()
                    .unwrap_or("unspecified completeness"),
            ));
        }
    }
    markdown
}

fn append_metrics_table<'a>(
    output: &mut String,
    rows: impl IntoIterator<Item = (&'a str, &'a Metrics)>,
) {
    output.push_str("| Scope (cases; valid supported) | Parse success | Exact structure | Exception | Frame P / R / F1 | Source | Cause | Suppressed | Panic | Error match |\n|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|\n");
    for (scope, metrics) in rows {
        output.push_str(&format!(
            "| {scope} (n={}; valid={}) | {} | {} | {} | {} / {} / {} | {} | {} | {} | {} | {} |\n",
            metrics.cases,
            metrics.valid_supported_cases,
            format_rate(metrics.parse_success_rate),
            format_rate(metrics.exact_structural_accuracy),
            format_rate(metrics.exception_extraction_accuracy),
            format_rate(metrics.stack_frame_precision),
            format_rate(metrics.stack_frame_recall),
            format_rate(metrics.stack_frame_f1),
            format_rate(metrics.source_location_accuracy),
            format_rate(metrics.cause_chain_accuracy),
            format_rate(metrics.suppressed_exception_accuracy),
            format_rate(metrics.panic_rate),
            format_rate(metrics.expected_error_match_rate),
        ));
    }
}

fn format_rate(value: Option<f64>) -> String {
    value.map_or_else(|| "n/a".to_owned(), |rate| format!("{:.2}%", rate * 100.0))
}

#[cfg(test)]
mod tests {
    use super::{GoldenOutcome, ModelCounts, apply_mutation, load_dataset};
    use perven::model::{Exception, SourceLocation, StackFrame, StackTrace};
    use std::path::Path;

    const MANIFEST: &str = "evaluation/datasets/v1/manifest.json";

    #[test]
    fn checked_in_goldens_and_mutations_match_the_core_parser() {
        let dataset = load_dataset(Path::new(MANIFEST)).expect("dataset should load");
        let mut mismatches = Vec::new();
        for case in dataset.cases {
            let actual = perven::parser::parse(&case.input);
            let matched = match (case.expected, actual) {
                (GoldenOutcome::Parsed { stack_trace }, Ok(actual)) => stack_trace == actual,
                (
                    GoldenOutcome::Error {
                        error_kind,
                        line_number,
                    },
                    Err(error),
                ) => {
                    let (actual_kind, actual_line) = super::parse_error_details(&error);
                    error_kind == actual_kind && line_number == actual_line
                }
                _ => false,
            };
            if !matched {
                mismatches.push(case.definition.id);
            }
        }
        assert!(mismatches.is_empty(), "golden mismatches: {mismatches:?}");
    }

    #[test]
    fn frame_precision_recall_and_f1_compare_semantic_frames() {
        let source = SourceLocation::File {
            file_name: "A.java".to_owned(),
            line_number: Some(1),
        };
        let expected = StackTrace {
            exception: Exception {
                exception_type: "E".to_owned(),
                message: None,
                frames: vec![
                    frame("A", "a", source.clone()),
                    frame("B", "b", source.clone()),
                ],
                frames_omitted: 0,
                cause: None,
                suppressed: Vec::new(),
            },
        };
        let actual = StackTrace {
            exception: Exception {
                exception_type: "E".to_owned(),
                message: None,
                frames: vec![frame("A", "a", source.clone()), frame("C", "c", source)],
                frames_omitted: 0,
                cause: None,
                suppressed: Vec::new(),
            },
        };
        let mut counts = ModelCounts::default();
        counts.add(&expected, Some(&actual));
        let metrics = super::Accumulator {
            model_cases: 1,
            model: counts,
            ..Default::default()
        }
        .metrics();

        assert_eq!(metrics.stack_frame_precision, Some(0.5));
        assert_eq!(metrics.stack_frame_recall, Some(0.5));
        assert_eq!(metrics.stack_frame_f1, Some(0.5));
    }

    fn frame(class_name: &str, method_name: &str, source: SourceLocation) -> StackFrame {
        StackFrame {
            class_name: class_name.to_owned(),
            method_name: method_name.to_owned(),
            source,
        }
    }

    #[test]
    fn mutation_operations_have_checked_in_input_and_expected_goldens() {
        let dataset = load_dataset(Path::new(MANIFEST)).expect("dataset should load");
        let base = dataset
            .cases
            .iter()
            .find(|case| case.definition.id == "synthetic-base")
            .expect("synthetic base should exist");
        for case in dataset
            .cases
            .iter()
            .filter(|case| case.definition.mutation.is_some())
        {
            let mutation = case.definition.mutation.as_ref().unwrap();
            let generated = apply_mutation(&base.input, &base.expected, &mutation.operation)
                .expect("declared mutation should be implemented");
            assert_eq!(
                generated.0, case.input,
                "input fixture for {}",
                case.definition.id
            );
            assert_eq!(
                generated.1, case.expected,
                "expected fixture for {}",
                case.definition.id
            );
        }
    }

    #[test]
    fn the_same_original_group_cannot_cross_dataset_splits() {
        let dataset = load_dataset(Path::new(MANIFEST)).expect("dataset should load");
        let original = dataset
            .cases
            .iter()
            .find(|case| case.definition.id == "d4j-dev-chart-14-001")
            .expect("Defects4J development case should exist")
            .definition
            .clone();
        let mut leaked = original.clone();
        leaked.dataset = "defects4j-held-out".to_owned();

        assert!(super::validate_split_assignments(&[original, leaked]).is_err());
    }

    #[test]
    fn panic_rate_uses_all_evaluated_cases() {
        let dataset = load_dataset(Path::new(MANIFEST)).expect("dataset should load");
        let case = dataset
            .cases
            .iter()
            .find(|case| case.definition.id == "d4j-dev-chart-14-001")
            .expect("valid case should exist");
        let mut accumulator = super::Accumulator::default();
        accumulator.observe(case, &super::ActualOutcome::Panic);

        let metrics = accumulator.metrics();
        assert_eq!(metrics.panic_rate, Some(1.0));
        assert_eq!(metrics.parse_success_rate, Some(0.0));
    }
}
