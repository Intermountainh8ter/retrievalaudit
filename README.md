# retrievalaudit

**Pre-registered RAG reproducibility auditor.** Pin the retriever,
corpus, generator, k, and reranker config; score retrieval
precision/recall@k and generator-vs-retrieved faithfulness with 95%
bootstrap CIs; emit one `Verdict ∈ {Scored, EmptyRetrieval, Unverified}`.

![status: initial scaffold](https://img.shields.io/badge/status-initial%20scaffold-lightgrey)
![language: Rust](https://img.shields.io/badge/language-Rust-blue)
![license: MIT](https://img.shields.io/badge/license-MIT-blue)

## Why

RAG rows are routinely non-comparable: the retriever's config
changed, the corpus gained documents, k went from 3 to 5, the
reranker's thresholds moved. Every one of those is a different row,
but almost no public RAG result commits all five. retrievalaudit is
the one-value row key (`manifest_sha256_hex`) plus the three signals
every reviewer wants to see.

## What is in this scaffold

- `RagManifest { retriever, corpus, generator, k, reranker_config_sha256_hex }`
- `precision_at_k`, `recall_at_k`, `faithfulness_score` — three per-query signals.
- `bootstrap_mean_ci` — 95% percentile CI, Pcg64Mcg, same recipe as the other crates.
- `audit(manifest, retrievals, truths, generations, …) -> AuditReport`
  — gates on §7 degenerate manifest and §5 always-empty retrieval
  before scoring.
- CLI: `canon`, `audit`, `version`. Exit codes 0/1/2 for
  Scored/EmptyRetrieval/Unverified.

## Lexical ladder (synthetic)

`retrievalaudit ladder` scores a seeded synthetic fixture (400 claims, seed 7;
no real RAG system) at four rungs. Results are in
`results/588-lexical-ladder.json`: the token-overlap-0.8 rung accepted
1.0 of contradicting passages (`/ladder/rungs/overlap_0_8/contradicting_accept_rate`)
and 0.0 of unrelated passages (`/ladder/rungs/overlap_0_8/unrelated_accept_rate`);
the exact-substring rung accepted 0.0 of contradicting passages. The fixture's
contradictions differ by one inserted negation or one swapped token by
construction, so this shows the signal's construction, not real-world rates.

### Negation guard

`results/589-negation-guard.json` adds a rung that keeps the 0.8 overlap test
and rejects a passage whose count of the token `not` differs from the claim's.
Its contradicting accept rate is 0.4975
(`/ladder/rungs/overlap_0_8_negation_guard/contradicting_accept_rate`), equal to
the fixture's value-swap share (`/ladder/value_swap_share`): negation-type
contradictions were rejected (`.../contradicting_negation_accept_rate`, 0.0) and
value-swap ones all accepted (`.../contradicting_value_swap_accept_rate`, 1.0).
The guard only sees the one token it was written for, on a synthetic fixture.

### Mixed passage

`results/590-mixed-passage.json` adds a passage holding the claim verbatim plus
its contradicting variant. The exact-substring rung accepted 1.0 of them
(`/ladder/rungs/exact_substring/mixed_accept_rate`), as did overlap 1.0. The
negation-guard rung accepted 0.4975
(`/ladder/rungs/overlap_0_8_negation_guard/mixed_accept_rate`), so that part of
the pre-registered expectation failed: its `not` count over the whole passage
rejects the negation-type mixes. Synthetic fixture.

### Paraphrase sweep

`results/1104-paraphrase-sweep.json` replaces each token of a supported 8-token
cited span with a synonym at probability p (2000 synthetic claims per p, seed 7)
and checks it with the 0.8 token-overlap verifier. The false-withhold rate at
p = 0.25 was 0.624 (`/paraphrase_sweep/false_withhold_rate_at_p_0_25`), inside
the pre-registered 0.55-0.72 range; it was 0.0 at p = 0.0
(`/paraphrase_sweep/false_withhold_rate_at_p_0_00`), the sweep was monotone
(`/paraphrase_sweep/monotone_nondecreasing`), and the first grid p above 0.5 was
0.25 (`/paraphrase_sweep/first_grid_p_above_0_5`). Synthetic fixture; the
independent-replacement model is an assumption, not a measured paraphrase rate.

### Pinpoint corruption

`results/1598-pinpoint-corruption.json` moves the cited sentence index of correct
citations by a seeded offset of 1 to 5 sentences (2000 synthetic citations, seed 7).
A verifier accepting the cited sentence plus or minus 1 sentence rejected 0.78 of them
(`/pinpoint_corruption/window_1/detection_rate`), inside the pre-registered 0.76-0.84
range; plus or minus 2 rejected 0.601 (`/pinpoint_corruption/window_2/detection_rate`),
the exact-pinpoint rung 1.0 and the document-level verifier 0.0
(`/pinpoint_corruption/document_level/detection_rate`). Detection was monotone in window
width. Synthetic fixture; the offset distribution is an assumption, not a measured rate.

### Score-gap vs max-score withholding

`results/1750-score-gap-sim.json` calibrates max-score and rank1-minus-rank2 gap withholding to the same 0.05 accepted-wrong budget (20000 synthetic queries per correlation, seed 7). At rho = 0.9 the gap rule's coverage minus the max rule's was 0.5519959575543204 (`/coverage_at_budget/gap_minus_max_at_rho_0_90`), above the pre-registered 0.02-0.30 range, so that expectation failed. The difference was -0.3095261845386534 at rho = 0 (`/coverage_at_budget/gap_minus_max_at_rho_0_00`): the gap rule was worse there, so the advantage is not an advantage at every correlation. Synthetic Gaussian fixture; the correlation form is an assumption.

### Withhold under a conformal budget

`results/700-withhold-conformal.json` simulates a verifier that sees missing
evidence but is blind to misleading evidence (3000 synthetic questions, seed 7,
half calibration, half test). No threshold met the accepted-wrong budget at
alpha 0.1 (`/withhold/alpha_0_1/feasible`, false), so every test answer was
withheld and the false-withhold fraction was 0.5407
(`/withhold/false_withhold_fraction_at_alpha_0_1`), inside the pre-registered
0.30-0.70 range. Missing evidence contributed 249 false withholds
(`/withhold/alpha_0_1/per_condition/missing/n_false_withhold`) against 104 for
misleading (`.../misleading/n_false_withhold`); sufficient evidence contributed
458 (`.../sufficient/n_false_withhold`). Synthetic fixture; the result mostly
shows that a blind spot makes the budget infeasible.

### Shared-wrong blind spot

`results/709-sharedwrong.json` simulates a fixed-threshold support verifier that
also passes misleading passages when parametric memory agrees with the passage
(3000 synthetic questions, seed 7). The false-withhold rate was 0.4399
(`/verifier/false_withhold_rate`), inside the pre-registered 0.30-0.55 range, and
memory-agreeing misleading questions supplied 0.6818 of accepted wrong answers
(`/verifier/agree_share_of_accepted_wrong`), above the pre-registered 0.5. The
accepted-wrong rate was 0.3586 (`/verifier/accepted_wrong_rate`). Both
expectations held; the pass rates are inputs, so this shows what the stated blind
spot implies, not any real verifier.

### Verifier strictness sweep

`results/728-strictness-sweep.json` sweeps an overlap-threshold verifier from
0.50 to 0.95 over 3000 synthetic claims (seed 7, 70% supported). The measured
unsupported rate rose monotonically (`/strictness_sweep/monotone_increasing`,
true) by 0.6797 (`/strictness_sweep/rise_in_measured_unsupported_rate`); false
rejections of supported claims supplied 0.8239 of the rise
(`/strictness_sweep/false_rejection_share_of_rise`), inside the pre-registered
0.50-0.95 range. Synthetic score distributions chosen by hand; this shows what
they imply, not a real verifier.

### Chunk support

`results/1122-chunk-support.json` places an 8-token supported span at a random
offset in a synthetic 2048-token document (2000 claims, seed 7) and counts it
supported only if it sits whole inside one chunk. At 64-token chunks with no
overlap the supported rate was 0.8975
(`/citation_support/chunk_64_overlap_0/supported_rate`), inside the
pre-registered 0.86-0.92 range (analytic 0.890625,
`/citation_support/chunk_64_overlap_0/analytic`); 25% overlap gave 1.0
(`/citation_support/chunk_64_overlap_25/supported_rate`), and the rate never
fell as chunk size grew (`/citation_support/monotone_in_chunk_size`, true).
Synthetic geometry only; it says nothing about real indexes or verifiers.


### Shift coverage

`results/1747-shift-coverage.json` calibrates a withholding threshold for an accepted-wrong
budget of 0.1 on 20000 synthetic questions (seed 7, 60% correct, Normal scores) and tests it on
sets whose wrong-answer scores are shifted up. With no shift the gap between realised
accepted-wrong rate and the budget was 0.00017 (`/shift/gap_at_delta_0_00`); at a 0.5 sd shift it
was 0.0926 (`/shift/gap_at_delta_0_50`), inside the pre-registered 0.05-0.12 range, and the gap
was non-decreasing over the grid (`/shift/gap_non_decreasing`). Synthetic fixture; the Gaussian
model and the shift form are assumptions.

## What is openly deferred (§9)

- No live retriever / generator drivers. The scaffold scores
  committed JSONL fixtures.
- No semantic faithfulness grader. The pinned signal is verbatim
  token overlap; semantic grading is a separate pre-reg clause.
- No cross-manifest comparison. The pre-reg forbids it as "replication";
  a future `compare --unreproducible` subcommand would make
  cross-manifest commentary explicit.

## Related

Part of the [bench](https://github.com/Intermountainh8ter?tab=repositories)
suite of pre-registered audit crates.

## License

MIT.

### Coverage cost of a memory-conflict check

`results/737-coverage-cost.json` adds a conflict check on accepted answers
(false-fire rate 0.2 on correct answers) to the shared-wrong verifier, same
3000-question synthetic fixture, seed 7. At catch rate 0.8 the accepted-wrong
rate fell from 0.3586 (`/coverage/unchecked/accepted_wrong_rate`) to 0.2594
(`/coverage/stated_check/accepted_wrong_rate`), so it was not halved
(`/coverage/stated_check_halves_accepted_wrong`, false). No catch rate on the
grid halved it (`/coverage/half_feasible_on_grid`, false), because wrong
accepted answers outside the memory-agreeing class are invisible to the check.
The pre-registered metric, read at catch 1.0, was -0.0014
(`/coverage/false_withhold_increase_at_half_accepted_wrong`), outside the
expected 0.05-0.25: the hypothesis is refuted. Synthetic fixture.

### Abstention layer in front of the shared-wrong verifier

`results/742-abstain-layer.json` puts a prompt-level abstention layer in front
of the shared-wrong verifier: it lets a stated 0.416 of misleading questions
through (`/abstain/stated_misleading_answer_rate`) and withholds the rest
(3000 synthetic questions, seed 7). The accepted-wrong rate fell from 0.3586
(`/abstain/verifier_alone/accepted_wrong_rate`) to 0.2601
(`/abstain/accepted_wrong_rate`), inside the pre-registered 0.15-0.35 range.
The false-withhold fraction moved from 0.4399
(`/abstain/verifier_alone/false_withhold_fraction`) to 0.4027
(`/abstain/false_withhold_fraction`). Synthetic fixture; it shows what the
stated pass-through rate implies, not any real model.

### Withhold cause

`results/1002-withhold-cause.json` labels each withheld answer on a 3000-question
synthetic fixture (seed 7) as retrieval miss, verifier false reject, or true
unsupported. At a verifier false-reject rate of 0.1 the false-withhold share of
withholds was 0.5802 (`/false_withhold/share_of_withholds`), inside the
pre-registered 0.50-0.70, and retrieval miss was 0.7765 of false withholds
(`/false_withhold/retrieval_miss_share_of_false_withholds`). In the sweep,
verifier false reject became the dominant false-withhold cause at a rate of 0.4
(`/false_withhold/sweep/4/dominant_false_withhold_cause`). Synthetic fixture; the
retrieval-miss dominance follows from the stated hit rate, not from any real system.

### Threshold sweep beside degenerate rows

`results/1023-threshold-sweep.json` sweeps a verifier threshold over 19 grid
points (0.05 to 0.95) on a synthetic fixture (3000 questions, seed 7). The
always-answer row's accepted-wrong rate is 0.3897
(`/sweep/always_answer/accepted_wrong_rate`) and the always-withhold row's
false-withhold fraction is 0.6103 (`/sweep/always_withhold/false_withhold_fraction`),
equal to the supported share (`/sweep/supported_share`). All 19 thresholds beat
both degenerate rows (`/sweep/n_thresholds_beating_both_degenerate`), inside the
pre-registered 5-19 range. Synthetic fixture with Beta score distributions
chosen by hand; it shows the sweep layout, not any real verifier.

### Abstention flip under unlabeled relevant items

`results/1032-abstention-flip.json` sweeps the share of truly relevant items
left unjudged (0.0 to 0.95, 3000 synthetic questions, seed 7). A threshold
responder at 0.5 has higher label accuracy at full labels, and always-abstain
overtakes it first at an unlabeled share of 0.5
(`/abstention/rank_flip_unlabeled_share`), inside the pre-registered 0.45-0.55
range. Never-abstain stayed below the threshold responder at every grid point
(`/abstention/never_abstain_below_threshold_everywhere`, true). Synthetic
fixture with one relevant item per answerable question.

### Support forms

`results/1088-support-forms.json` scores a single-passage token-overlap verifier
at 0.8 on 400 seeded synthetic 8-token claims per support form (seed 7). It
withheld split-support claims at 0.7425
(`/false_withhold_rate/by_class/split_support`), inside the pre-registered
0.60-0.85 range; exact quote (`.../exact_quote`) and numeric reformatting
(`.../numeric_reformat`) were withheld at 0.0, paraphrase at 0.66
(`.../paraphrase`). Its false-accept rate on negation-form unsupported claims
was 1.0 (`/false_accept_rate/by_class/negation`). Synthetic fixture; the rates
follow from the construction, not from any real verifier.

### Verifier-family spread

`results/1561-verifier-spread.json` runs three verifier families over one fixed
synthetic claim set (3000 claims, five support forms in equal shares, seed 7).
The measured unsupported rate was 0.6 for exact span
(`/rates/exact_span_unsupported`), 0.278 for 0.8 token overlap
(`/rates/overlap_0_8_unsupported`) and 0.2723 for weighted overlap
(`/rates/weighted_overlap_0_8_unsupported`); the spread was 0.3277
(`/rates/unsupported_spread`), inside the pre-registered 0.20-0.80 range.
Exact-vs-overlap agreement on the unsupported label was 0.678
(`/agreement_on_unsupported_label/exact_vs_overlap`). The weights stand in for
idf and the fixture is synthetic; it shows the family effect by construction,
not any real verifier's rate.

### System ranking across verifier families

`results/1567-system-rank.json` scores two synthetic systems (A: 70% exact quote,
30% negation; B: 20% exact quote, 60% paraphrase, 20% negation; 3000 claims each,
seed 7) with the three verifier families. The exact-span B-minus-A unsupported gap
was 0.6 (`/ranking/exact_span_gap_b_minus_a`), at the edge of the pre-registered
0.4-0.6 range, but the pre-registered ordering flip failed: the 0.8 overlap gap was
0.39266666666666666 (`/ranking/overlap_0_8_gap_b_minus_a`), not negative, and the weighted
gap was 0.313 (`/ranking/weighted_overlap_0_8_gap_b_minus_a`). All three families
ordered A better than B (`/ranking/families_disagreeing_with_truth` = 3) while the true gap was
-0.09999999999999998 (`/ranking/true_gap_b_minus_a`): the negation items quote the claim verbatim,
so every verifier accepts them. Synthetic fixture; the mixes are assumptions.

### Citation faithfulness

`results/1604-citation-faithfulness.json` scores 2000 synthetic citations (seed 7; equal
thirds true-source, entailing distractor retaining each of 8 claim tokens with probability
0.9, and irrelevant) with a 0.8 token-overlap correctness check. It accepted 1.0 of
true-source citations (`/citations/true_source_accept_rate`), 0.8335832083958021 of
distractors (`/citations/distractor_accept_rate`) and 0.0 of irrelevant ones
(`/citations/irrelevant_accept_rate`), so the share of accepted citations that are
unfaithful by construction was 0.45461978740801307
(`/citations/correct_but_unfaithful_share`), inside the pre-registered 0.40-0.50 range;
a mark-everything-correct baseline gives 0.6665
(`/citations/mark_all_correct_unfaithful_share`). Synthetic fixture; the retention
probability is an assumption, not a measured rate.

### Withhold rules

`results/1728-withhold-rules.json` draws 2000 synthetic claim-citation pairs (seed 7;
shares 0.5 supported, 0.25 partial, 0.25 unsupported; Gaussian verifier scores) and compares a
binary threshold at 0.65 with a three-way rule that withholds below 0.35 and flags 0.35 to 0.65.
The binary false-withhold rate was 0.141 (`/withhold_rules/binary/false_withhold_rate`), inside the
pre-registered 0.12-0.20; the three-way rate was 0.002 (`/withhold_rules/three_way/false_withhold_rate`).
The three-way rule missed 0.158 of unsupported claims (`/withhold_rules/three_way/missed_unsupported_rate`)
versus 0.006 for binary (`/withhold_rules/binary/missed_unsupported_rate`), a gap of 0.152
(`/withhold_rules/missed_unsupported_gap`). Synthetic fixture; the score model is an assumption.

### Unanswerable-share sweep

`results/1737-unanswerable-sweep.json` applies the 1728 binary rule (threshold 0.65) to 4000 synthetic
questions per unanswerable share from 0.05 to 0.50 (seed 7; answerable score mean 0.8, unanswerable 0.2, sd 0.15).
The answerable false-withhold rate stayed flat: its range across shares was 0.0131
(`/unanswerable_sweep/answerable_false_withhold_range`). The share of all withholds that were false fell
from 0.7534 at share 0.05 (`/unanswerable_sweep/by_share/0.05/false_share_of_withholds`) to 0.1354 at
share 0.50 (`/unanswerable_sweep/by_share/0.50/false_share_of_withholds`), inside the pre-registered
0.10-0.18, with the verifier unchanged. Synthetic fixture; the Gaussian score model is an assumption.

### FDR per sentence

`results/1752-fdr-sim.json` compares Benjamini-Hochberg per-sentence withholding at q = 0.1 with one
answer-level min-score threshold at the same budget (20000 test answers of 4 cited sentences, seed 7).
BH's kept false-discovery proportion was 0.0297 (`/fdr_sim/bh_kept_false_discovery_proportion`), inside
the pre-registered 0.02-0.04 range. BH kept 0.1872 of supported sentences
(`/fdr_sim/bh_kept_share_of_supported`) against 0.0607 for the answer-level rule
(`/fdr_sim/answer_level_kept_share_of_supported`), whose kept false-discovery proportion was 0.0935
(`/fdr_sim/answer_level_kept_false_discovery_proportion`). Synthetic Gaussian scores with independent
sentences; the unsupported share of 0.3 is an assumption.

### PPV of withholding

`results/1754-ppv-sim.json` sweeps the base rate of unsupported citations for a verifier with TPR 0.9 and
FPR 0.1 (200000 synthetic answers per base rate, seed 7). At base rate 0.02 the single-check rule's
false-withhold share (supported answers among withheld) was 0.8427
(`/single_check/false_withhold_share_at_low_base_rate`) and the rule requiring two independent checks to
both flag gave 0.3705 (`/two_check/false_withhold_share_at_low_base_rate`), inside the pre-registered
0.30-0.46 range. Synthetic fixture; independence of the two checks and fixed TPR/FPR are assumptions.

### Audit size

`results/1755-audit-size-sim.json` sets a keep-threshold at the 10th-percentile score of n audited supported
citations (Normal(0.7,0.15) scores, 4000 replicates per n, one held-out draw of 200000, seed 7) and counts
replicates whose realised held-out recall is below the 0.90 target. At n=50 the shortfall rate was 0.4075
(`/summary/realised_recall_shortfall_rate_at_n50`), inside the pre-registered 0.38-0.58 range. The rest of
the hypothesis failed: the rate at n=500 was 0.426 (`/summary/realised_recall_shortfall_rate_at_n500`), not
below that at n=50 (`/summary/shortfall_not_larger_at_n500_than_n50` is false), and it never fell below 0.20
at any audited size (`/summary/first_n_with_shortfall_below_0_20` is null). A sample percentile lands below
the true one about half the time at any n, so more audits narrow the interval but do not make the target
safe. The Clopper-Pearson width of the audit recall fell from 0.2475 at n=20 to 0.0380 at n=1000
(`/audit_size_sim/grid`). Synthetic Gaussian fixture; independence of audited and held-out scores is an assumption.

### Risk-coverage

`results/1756-risk-coverage-sim.json` compares two synthetic verifier score shapes (200000 answers, 0.2 unsupported, seed 7):
equal-variance Normal, and a supported-score mixture with a 0.03-weight wide tail whose main-component mean was tuned
to match risk at 90% coverage. Risk at 90% coverage was 0.12635 for shape A and 0.12635555555555555 for shape B
(`/risk_coverage_sim/risk_gap_at_90_abs`, 5.5555555555641956e-06), so the one-threshold comparison ties them. Their AURC differed by 0.010984483466789367
(`/risk_coverage_sim/aurc_gap_abs`), inside the pre-registered 0.01-0.08 range, and the curves crossed once on the 50%-100% grid
(`/risk_coverage_sim/crossings_50_100`). The tail weight was changed twice before this run because tuning was infeasible at 0.3 and 0.1
(see `preregistration_additions.md`). Synthetic Gaussian shapes; the gap is just above the lower bound.

### Two-verifier rule

`results/1761-two-verifier-sim.json` draws two synthetic Normal-score verifiers (means +1 and -1, 20% unsupported claims, 200000 claims, seed 7) with shared noise. At noise correlation 0.8 the kept-set unsupported rate under withhold-if-either minus that under withhold-if-both was -0.026863662176059944 (`/union_minus_intersection/kept_unsupported_rate_gap`), inside the pre-registered -0.035 to -0.018 range. The absolute gap at correlation 0.0 was larger (`/union_minus_intersection/abs_gap_at_corr_0_0_larger_than_at_0_8`), and withhold-if-either withheld more supported claims at every tested correlation (`/union_minus_intersection/either_withholds_more_supported_at_every_corr`). Synthetic fixture; Gaussian scores and the shared-noise model are assumptions.

### Deletion leak

`results/1779-deletion-leak-sim.json` tombstones a fraction of a 10000-item synthetic index; each of 2000 queries visits 8 uniformly drawn items and returns the top 5 non-tombstoned. A result-only audit flagged 0.0 of queries at every deleted fraction by construction, while a path audit that flags any visited tombstoned item had a touch-minus-result gap of 1.0 at f = 0.70 (`/summary/touch_rate_minus_result_rate_at_f_0_70`), inside the pre-registered 0.99-1.0 range; the gap was monotone nondecreasing (`/summary/gap_monotone_nondecreasing`). Synthetic fixture; the uniform-visit model is an assumption.

### Link-failure sim

`results/1796-link-failure-sim.json` gives each of 3000 synthetic correct answers one citation link whose fetch fails independently per attempt (seed 7). At a failure rate of 0.10 a withhold-on-failure verifier lost 0.10733 of correct answers (`/link_failure_sim/lost_correct_share_no_recheck_at_q_0_10`), inside the pre-registered 0.09-0.11 range; one re-check cut the loss to 0.011 (`/link_failure_sim/lost_correct_share_one_recheck_at_q_0_10`), under the 0.02 bound. Synthetic fixture; independence of failures across attempts is an assumption, not a measured link-failure rate.

### Multi-link gates

`results/1800-link-multi-sim.json` gives each of 20000 synthetic correct answers n independent citation links failing at rate q (seed 7). At q = 0.10 and n = 5 a strict gate (withhold if any link fails) withheld 0.4085 of answers (`/link_multi_sim/strict_withhold_share_at_q_0_10_n_5`), inside the pre-registered 0.39-0.43 range; a lenient gate (withhold on two or more failures) withheld 0.08315 (`/link_multi_sim/lenient_withhold_share_at_q_0_10_n_5`). The strict share was monotone nondecreasing over the grid (`/link_multi_sim/strict_monotone_nondecreasing`). Synthetic fixture; independence of link failures is an assumption, not a measured rate.

### Withhold floor

`results/1801-withhold-floor-sim.json` sweeps a citation verifier's false-reject rate on 20000 synthetic answers (seed 7, unsupported share 0.2, miss rate on unsupported answers 0.1). At a false-reject rate of 0.3 it withheld 0.2961598501404933 of supported answers (`/withhold_floor/false_withhold_share_at_reject_0_30`), inside the pre-registered 0.29-0.31 range, and delivered 0.0209 of all answers as unsupported (`/withhold_floor/unsupported_delivered_share_at_reject_0_30`). The always-withhold responder had the lowest unsupported-delivered share on the grid (`/withhold_floor/always_withhold_lowest_unsupported_delivered`) and a net-useful score of 0.0, below every verifier at or under 0.5 false-reject (`/withhold_floor/always_withhold_net_below_verifiers_reject_le_0_50`). Synthetic fixture; independent verifier errors are an assumption.

### Verifier agreement

`results/2039-verifier-agreement.json` runs a 0.8 and a 0.5 token-overlap verifier on the same 20000 synthetic 8-token citations (seed 7) and reports the Jaccard agreement of their flag sets. At a planted unsupported rate of 0.5 the agreement was 0.4608 (`/negative_agreement/0.5/agreement`), inside the pre-registered 0.40-0.52 range, so the two verifiers flagged largely different items although both saw identical input. Synthetic fixture; the replaced-token model is an assumption, not a measured rate.

### Surface forms

`results/2045-surface-forms.json` changes each of 8 tokens of a supported cited span at probability 0.25 by one raw-string surface change (2000 synthetic claims per class, seed 7). A raw whitespace-split 0.8 token-overlap verifier falsely withheld 0.655 of case-changed spans (`/per_class/case/raw/false_withhold_rate`), inside the pre-registered 0.55-0.72 range; the other classes were 0.622 to 0.6405 (`/per_class/punctuation/raw/false_withhold_rate`, `/per_class/nbsp/raw/false_withhold_rate`, `/per_class/hyphenation/raw/false_withhold_rate`, `/per_class/thousands/raw/false_withhold_rate`). The normalising verifier withheld 0.0 in every class (`/per_class/case/normalised/false_withhold_rate`). Synthetic fixture; independent per-token changes are an assumption, not a measured rate.

### Claim length

`results/2047-claim-length.json` applies a per-token replacement probability of 0.10 to supported cited spans of 4 to 64 tokens (2000 synthetic claims per length, seed 7) and checks them with the 0.8 token-overlap verifier. The false-withhold rate at 16 tokens was 0.0785 (`/claim_length/by_length/l16/false_withhold_rate`), inside the pre-registered 0.055-0.085 range (exact binomial 0.0684, `/claim_length/by_length/l16/analytic`). It was 0.358 at 4 tokens (`/claim_length/by_length/l4/false_withhold_rate`) and 0.179 at 8 (`/claim_length/by_length/l8/false_withhold_rate`), and fell with length (`/claim_length/strictly_decreasing_in_length`). Synthetic fixture; independent per-token replacement is an assumption, not a measured rate.

### Distractor ladder

`results/2067-distractor-ladder.json` adds 0, 1, 2 and 4 planted distractor passages to a gold passage (20000 synthetic questions per rung, seed 7) and counts how often a stub reader citing the highest token overlap cites a distractor. The rate rose from 0.0 at 0 distractors to 0.2463, 0.3695 and 0.51545 at 1, 2 and 4 (`/ladder/distractor_citation_rate_at_max_rung`), inside the pre-registered 0.50-0.75 range and below the uniform random-citation floor of 0.8 (`/ladder/random_floor_at_max_rung`); the ladder was strictly increasing (`/ladder/strictly_increasing`). Synthetic fixture; independent per-token matches are an assumption, not a measured retriever.

### Split evidence

`results/2078-split-evidence.json` spreads the 8 cited tokens of 2000 supported synthetic claims
over two retrieved passages (each token in either passage with probability 0.5, seed 7). A
per-passage 0.8 token-overlap verifier falsely withheld 0.9265
(`/per_type/split_evidence/per_passage/false_withhold_rate`), inside the pre-registered 0.90-0.96
range, with a bootstrap interval of 0.915 to 0.938; a joint-passage verifier over the concatenation
withheld 0.0 (`/per_type/split_evidence/joint_passage/false_withhold_rate`). Synthetic fixture;
independent token placement is an assumption, not a measured retriever behaviour.

### Target-withhold sim (SIMULATED)

`results/2094-target-withhold.json` sets the verifier threshold so 0.133 of unanswerable questions are accepted (20000 per class, seed 7, equal-variance Gaussian scores). The false-withhold share of answerable questions was 0.1847 at d' = 2.0 (`/summary/false_withhold_share_at_target_dprime_2_0`), inside the pre-registered 0.165-0.21 range; 0.53005 at d' = 1.0 (`/summary/false_withhold_share_at_target_dprime_1_0`) and 0.0264 at d' = 3.0 (`/summary/false_withhold_share_at_target_dprime_3_0`). The decrease was monotone across the grid (`/summary/monotone_decreasing`). Synthetic scores; the Gaussian assumption is not a measured verifier.
