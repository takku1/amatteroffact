# Review Documentation Index

## Persistent Review Files

| File | Purpose |
|------|---------|
| `FINDINGS.md` | Active defect register with severity and status |
| `MATHEMATICAL_AUDIT.md` | Equations, derivations, dimensions and limiting cases |
| `SOURCE_AUDIT.md` | Findings tied to actual commits, files and functions |
| `FORCED_BEHAVIOR.md` | Artificial constraints, proxies, hardcoded assumptions and unjustified approximations |
| `SCIENTIFIC_REFERENCES.md` | Verified literature and authoritative data sources |
| `EXPERIMENT_SPECIFICATIONS.md` | Quantitative, reproducible physical benchmarks |
| `VALIDATION_RESULTS.md` | Executed experiments and measured outcomes |
| `CONSERVATION_AUDIT.md` | Mass, species, momentum, angular momentum and energy accounting |
| `UNSUPPORTED_MECHANISMS.md` | Missing capabilities and validity limitations |
| `NUMERICAL_METHODS.md` | Numerical technique comparisons and applicability |
| `IMPLEMENTATION_RECOMMENDATIONS.md` | Actionable corrections for the implementation agent |
| `REVIEW_CHANGELOG.md` | Review history, resolved findings and newly discovered issues |

## **Review Agent Responsibilities**

- **Scientific correctness**: Mathematical verification, dimensional consistency, sign conventions
- **Source audit**: Findings tied to actual commits, files and functions
- **Experimental validation**: Independent execution and measurement of physical behavior
- **Constraint audit**: Hardcoded assumptions, arbitrary thresholds, invented properties
- **Numerical methods**: Stability, convergence, conservation properties
- **Coordinate invariance**: Rotational invariance, objectivity

### **Evidence Hierarchy**

| Verdict | Meaning |
|---|---|
| PASS | Predetermined quantitative criteria satisfied |
| FAIL | Quantitative criteria violated |
| UNSUPPORTED | Required physical mechanism unavailable |
| INCONCLUSIVE | Evidence insufficient to establish correctness |
| NOT RUN | Experiment has not been executed |

### **Review Cycle**

1. Inspect latest repository commit and working-tree state
2. Identify new or modified physical mechanisms
3. Research and independently verify the governing science
4. Audit the actual production implementation
5. Inspect or execute quantitative experiments
6. Identify discrepancies and underlying causes
7. Record findings in persistent Markdown documents
8. Communicate actionable corrections to the implementation agent
9. Reevaluate corrections against subsequent experimental evidence
10. Close verified findings and continue to the next unresolved mechanism

### **Key Distinctions**

- **Confirmed defect**: Actual source code violation of physical/mathematical principles
- **Unsupported mechanism**: Required capability absent from implementation
- **Reviewer interpretation error**: Misreading or misquoting source code
- **Verified hypothesis**: Supported by experimental evidence and analytical benchmarks
- **Unverified hypothesis**: Insufficient evidence; requires execution data

---

## **How to Use This Review Space**

1. **Start with `FINDINGS.md`** — the active defect register
2. **Consult `MATHEMATICAL_AUDIT.md`** for equation verification
3. **Check `SOURCE_AUDIT.md`** for commit-level evidence
4. **Review `VALIDATION_RESULTS.md`** for executed experiment outcomes
5. **Review `CONSERVATION_AUDIT.md`** for conservation law compliance
6. **Reference `SCIENTIFIC_REFERENCES.md`** for authoritative sources
7. **Review `UNSUPPORTED_MECHANISMS.md`** for capability gaps
8. **Use `IMPLEMENTATION_RECOMMENDATIONS.md`** for actionable corrections

---

## **Review Agent Guidelines**

- **Never** claim execution capabilities without running tests
- **Always** distinguish source inspection from experimental validation
- **Always** distinguish confirmed defects from unverified hypotheses
- **Document** all findings with persistent identifiers
- **Coordinate** with implementation and testing agents
- **Maintain** persistent file structure under `review/`
- **Record** all environment and execution details
- **Do not** repeatedly generate complete replacement reports when only a few findings have changed
- **Do** update findings in-place with new evidence