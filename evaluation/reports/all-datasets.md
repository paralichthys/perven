# All Available Dataset Evaluation

- Parser Git revision: `e47347b`
- Curated golden dataset version: `1.0.0`
- Full Defects4J imported corpus SHA-256: `0742717d33062b9070606f5964c1cbd122629bf5a74c1507614c9ed6940b128c`

## Curated Golden and Synthetic Dataset

- Cases: 17; valid supported: 14
- Parse success: 100.00%
- Exact structural accuracy: 100.00%
- Includes Defects4J development/held-out goldens, external project goldens, and separate synthetic robustness cases.
- Detailed metrics: [evaluation.md](evaluation.md).

## Full Imported Defects4J Corpus (Acceptance Only)

- Trace files: 1793; project/bug groups: 864; projects: 17.
- Parsed successfully: 1793/1793 (100.00%).
- No expected outputs exist for this full corpus, so semantic accuracy is not measured.

| Project | Traces | Parsed | Parse success |
|---|---:|---:|---:|
| Chart | 92 | 92 | 100.00% |
| Cli | 69 | 69 | 100.00% |
| Closure | 548 | 548 | 100.00% |
| Codec | 43 | 43 | 100.00% |
| Collections | 38 | 38 | 100.00% |
| Compress | 72 | 72 | 100.00% |
| Csv | 24 | 24 | 100.00% |
| Gson | 34 | 34 | 100.00% |
| JacksonCore | 53 | 53 | 100.00% |
| JacksonDatabind | 132 | 132 | 100.00% |
| JacksonXml | 12 | 12 | 100.00% |
| Jsoup | 145 | 145 | 100.00% |
| JxPath | 37 | 37 | 100.00% |
| Lang | 124 | 124 | 100.00% |
| Math | 176 | 176 | 100.00% |
| Mockito | 118 | 118 | 100.00% |
| Time | 76 | 76 | 100.00% |

## Bugs.jar Pilot (Acceptance Only)

- Traces: 5 across 3 projects; parsed successfully: 5/5 (100.00%).
- No manually verified goldens or Java runtime metadata were available; semantic accuracy is not measured.
- Source logs were evaluated from local temporary downloads and are not bundled in this report.
- Sources: [ACCUMULO-151](https://github.com/ucd-plse/On-the-Reproducibility/blob/master/section-2/first-run/bugs-dot-jar/original/bugs-dot-jar_ACCUMULO-151_b007b22e.log), [CAMEL-6889](https://github.com/ucd-plse/On-the-Reproducibility/blob/master/section-2/first-run/bugs-dot-jar/original/bugs-dot-jar_CAMEL-6889_cd40b712.log), [OAK-3763](https://github.com/ucd-plse/On-the-Reproducibility/blob/master/section-2/first-run/bugs-dot-jar/original/bugs-dot-jar_OAK-3763_ab1a0cc2.log).

| Project | Traces | Parsed | Frames parsed | Parse success |
|---|---:|---:|---:|---:|
| Accumulo | 1 | 1 | 31 | 100.00% |
| Camel | 2 | 2 | 9 | 100.00% |
| Jackrabbit Oak | 2 | 2 | 68 | 100.00% |

## Interpretation

Do not combine these percentages: the curated Defects4J gold subset overlaps the full imported corpus; the full imported Defects4J corpus and Bugs.jar pilot are acceptance-only; and the golden report uses semantic gold comparisons. Synthetic robustness cases are reported only in curated_golden_evaluation.by_dataset.

Acceptance means Perven returned structured output without a tool error. It does not establish that the output matches the true exception tree or frames unless a manually verified golden is available.
