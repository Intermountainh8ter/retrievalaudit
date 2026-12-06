# Pre-registration additions

## 2026-11-24T12:35:41Z lexical-ladder proposal:f7a0048f67097636c62fb4f72cf017267e24532b3ff9606b6244b84c6f06581b

Hypothesis: on a seeded synthetic fixture of 400 claims where the contradicting
passage differs from the supporting one by a single negation or value token, the
token-overlap-0.8 rung accepts at least 0.80 of contradicting passages while
accepting at most 0.05 of unrelated passages, so the verbatim-token faithfulness
signal of section 3 cannot detect contradiction.

Metric: /ladder/rungs/overlap_0_8/contradicting_accept_rate (expected at least 0.80).

Falsifier: overlap_0_8 contradicting accept rate below 0.60, or unrelated accept
rate above 0.05 (fixture not discriminating).

The fixture is synthetic by construction (seed 7, generated in-crate); it
measures the signal's construction, not any real RAG system.

## 2026-11-24T12:39:24Z negation-guard proposal:7412035f18af872cb1ed17fdcdba45d1aa0137c717c60057ff33f8ce250cd992

Hypothesis: on the seeded synthetic fixture (400 claims, seed 7) a negation-guard
rung (overlap 0.8 plus rejection when the passage's count of the token "not"
differs from the claim's) rejects every negation-type contradiction but accepts
every value-swap contradiction, so its overall contradicting accept rate equals
the value-swap share of the fixture, between 0.40 and 0.60, while supporting
accept stays 1.0 and unrelated accept stays at most 0.05.

Metric: /ladder/rungs/overlap_0_8_negation_guard/contradicting_accept_rate
(expected between 0.40 and 0.60, down from 1.0 at overlap_0_8).

Falsifier: negation-guard contradicting accept rate outside 0.40-0.60,
supporting accept below 1.0, or any negation-type contradiction accepted.

The fixture is synthetic by construction; it measures the signal's construction,
not any real RAG system.

## 2026-11-24T12:43:14Z mixed-passage proposal:94f45988cfb7b3f37d7e9cfae790f6620717e699348c376f04eebf929ce4e658

Hypothesis: on the seeded synthetic fixture (400 claims, seed 7) a passage that
contains the claim verbatim and also a one-token contradicting variant of it
(supporting passage followed by contradicting passage) is accepted by every
lexical rung, including exact_substring and the negation-guard rung, so
mixed_accept_rate is 1.0 at each rung, while unrelated accept stays 0.0.

Metric: /ladder/rungs/exact_substring/mixed_accept_rate (expected 0.95-1.0;
also expected 1.0 at overlap_1_0 and overlap_0_8_negation_guard).

Falsifier: mixed_accept_rate below 0.95 at exact_substring, or unrelated accept
above 0.05, or supporting accept below 1.0. (Noted before running: the
negation-guard rung counts the token "not" over the whole passage, so it may
reject mixed passages of negation type; that part of the claim may fail.)

The fixture is synthetic by construction; it measures the signal's construction,
not any real RAG system.

## 2026-11-27T20:17:53Z withhold-conformal proposal:c0cc512cf0e6ca45377fd9da16f38a1f34f09a0b76c8cd7858c3b1e8f3320cc2

Hypothesis: on a seeded synthetic fixture (3000 questions, seed 7, equal thirds
sufficient/missing/misleading evidence; answer-correct probability 0.9/0.5/0.2
by condition; verifier score blind to the misleading condition, i.e. drawn from
the same distribution as sufficient), a split-conformal threshold set for an
accepted-wrong budget alpha=0.1 withholds answers of which a large share were
correct, so false_withhold_fraction at alpha 0.1 lies between 0.30 and 0.70 and
the missing-evidence condition contributes more false withholds than the
misleading condition.

Metric: /withhold/false_withhold_fraction_at_alpha_0_1 (expected 0.30-0.70).

Falsifier: false_withhold_fraction at alpha 0.1 outside 0.30-0.70, or the
misleading condition contributing as many or more false withholds than the
missing condition, or the realised accepted-wrong rate on the test split
exceeding alpha by more than 0.03.

Noted before running: the threshold rule requires (wrong+1)/(accepted+1) <= alpha
on the calibration half; if no threshold is feasible, everything is withheld
and the result reports that. The fixture is synthetic by construction.

## 2026-11-27T21:06:24Z sharedwrong proposal:e22bf20eb2524798ac9b9df8930afa2fba6520c08b242b313562010631af5574

Hypothesis: on a seeded synthetic fixture (3000 questions, seed 7, equal thirds
sufficient/missing/misleading evidence; answer-correct probability 0.9/0.5/0.2;
half of misleading questions have parametric memory agreeing with the passage;
a fixed support test passes 0.95 of sufficient and memory-agreeing misleading
cases but only 0.10 of missing and memory-disagreeing misleading cases), the
fraction of withheld answers that were correct lies between 0.30 and 0.55, and
memory-agreeing misleading questions supply more than half of all accepted
wrong answers.

Metric: /verifier/false_withhold_rate (expected 0.30-0.55; analytic expectation
about 0.41). Secondary: /verifier/agree_share_of_accepted_wrong (expected > 0.5).

Falsifier: false_withhold_rate outside 0.30-0.55, or agree_share_of_accepted_wrong
of 0.5 or less.

The fixture is synthetic by construction; it measures what the stated blind
spot implies, not any real verifier.

## 2026-11-27T22:32:45Z strictness proposal:04dd6e3f64ffa8f3a45481cd7b3fdb97003dd18293a7726a3afd97eca38bf063

Hypothesis: on a seeded synthetic fixture (3000 claims, seed 7, 70% supported;
verifier overlap score ~ clipped normal, mean 0.85 sd 0.12 for supported and
mean 0.45 sd 0.20 for unsupported), raising the verifier threshold from 0.50 to
0.95 (grid step 0.05; a claim is measured unsupported when its score is below
the threshold) raises the measured unsupported rate, and more than half of that
rise comes from false rejection of supported claims.

Metric: /strictness_sweep/false_rejection_share_of_rise (expected 0.50-0.95;
analytic expectation about 0.8).

Falsifier: false_rejection_share_of_rise of 0.50 or less, or measured
unsupported rate not increasing monotonically with threshold across the grid.

The fixture is synthetic by construction; it shows what the stated score
distributions imply, not any real verifier.

## 2026-11-27T23:14:02Z coverage proposal:6168274c6245a97459bd3a2feaa40539c4cb16b38226b001bd3dba05dd9ac3bd

Hypothesis: on the 3000-question synthetic fixture (seed 7) where
memory-agreeing misleading passages pass a support verifier, a conflict check
applied to accepted answers that fires on memory-agreeing misleading answers
with probability 0.8 and on correct accepted answers with probability 0.2
halves the accepted-wrong rate relative to the unchecked verifier only by
raising the false-withhold fraction (correct share of withheld answers) by at
least 0.05 over the unchecked verifier. Catch rate is swept on a 0.05 grid; the
metric is read at the smallest catch rate that halves the rate, or at catch 1.0
if none does (flagged by half_feasible_on_grid).

Metric: /coverage/false_withhold_increase_at_half_accepted_wrong (expected
0.05-0.25).

Falsifier: increase below 0.05, or the accepted-wrong rate not halved at the
0.8 catch rate (reported as stated_check_halves_accepted_wrong).

Synthetic fixture; it shows what the stated catch and false-fire rates imply,
not any real verifier.

## 2026-11-27T23:45:22Z abstain proposal:adf2b0254b74bda902855582f179d33780c807be293e6787f1656ce164910abc

Hypothesis: on the 3000-question synthetic shared-wrong fixture (seed 7), a
prompt-level abstention layer that lets a stated 0.416 of misleading questions
through to the verifier (the rest are withheld before verification) lowers the
accepted-wrong rate below the verifier-alone value of 0.3586, but leaves it
above 0.15 because missing-evidence wrong answers and memory-agreeing
misleading answers still pass.

Metric: /abstain/accepted_wrong_rate (expected 0.15-0.35, decreasing from
0.3586).

Falsifier: accepted_wrong_rate at or above 0.3586, or below 0.15. The false-withhold
fraction is reported alongside as a cost.

Synthetic fixture; it shows what the stated pass-through rate implies, not any
real model.

## 2026-11-29T19:41:48Z withhold-cause proposal:867ee3c1cecc1294d9d4c25edc2559e547e3b79559bd1edf27183c6ce98af0e5

Hypothesis: on a 3000-question seeded synthetic fixture (seed 7; 0.8
answerable, retrieval hit rate 0.75, verifier rejects 0.9 of unanswerable and
false-rejects 0.1 of retrieved supported claims), the false-withhold share of
all withholds lies between 0.50 and 0.70, and retrieval miss is the dominant
cause (more than half of false withholds) at false-reject rates 0.05 and 0.1,
but verifier false reject overtakes retrieval miss at a false-reject rate of
0.4.

Metric: /false_withhold/share_of_withholds (expected 0.50-0.70, about 0.59 at
false-reject rate 0.1; retrieval-miss share of false withholds about 0.77).

Falsifier: share outside 0.50-0.70 at false-reject rate 0.1, or retrieval miss
not dominant at 0.1, or verifier false reject not dominant at 0.4.

Synthetic fixture; it shows what the stated rates imply, not any real system.

## 2026-11-29T21:27:00Z threshold-sweep proposal:e8cfa526921800468c73470ed5e3af715dff96a9dd2a6e4bb60d59993ec58579

Hypothesis: on a 3000-question seeded synthetic fixture (seed 7; 40% of
answers unsupported; verifier score Beta(5,2) for supported and Beta(2,5) for
unsupported answers), a verifier threshold sweep from 0.05 to 0.95 in steps of
0.05 (19 thresholds; accept iff score >= threshold) has at least 5 and at most
19 thresholds whose accepted-wrong rate (unsupported share of accepted answers)
is below the always-answer row's AND whose false-withhold fraction (supported
share of withheld answers) is below the always-withhold row's. The
always-withhold row's false-withhold fraction equals the fixture's supported
share.

Metric: /sweep/n_thresholds_beating_both_degenerate (expected integer in 5-19).

Falsifier: fewer than 5 thresholds beat both degenerate rows, or the
always-withhold false-withhold fraction differs from the supported share.

Synthetic fixture; it shows what the stated score distributions imply, not any
real verifier.

## 2026-11-29T22:17:43Z abstention-flip proposal:11ad276bfd5d393f80ad93eef926886595772ea56ea4de546fd5a9241dcab8c7

Hypothesis: on a 3000-question seeded synthetic fixture (seed 7; 60% truly
answerable; verifier score Beta(5,2) if answerable, Beta(2,5) otherwise; each
relevant item unjudged with probability u; a question is labeled
should-abstain unless a relevant item is judged), label accuracy of the
threshold responder at 0.5 falls below always-abstain accuracy first at an
unlabeled share between 0.45 and 0.55 (about 0.5 on the 0.05 grid; analytic
crossing about 0.46), and never-abstain accuracy stays below the threshold
responder at every grid point.

Metric: /abstention/rank_flip_unlabeled_share (expected 0.45-0.55).

Falsifier: rank-flip share outside 0.45-0.55 or absent, or never-abstain
accuracy at or above the threshold responder at any grid point.

Synthetic fixture; it shows what the stated assumptions imply, not any real
judgment set.

## 2026-11-30T03:17:39Z support-forms proposal:1e535858289c43d12f43a38c4bdb86ea6378eb1cac8b383fb8e845ee36878897

Hypothesis: on 400 seeded synthetic claims of 8 tokens per support form
(seed 7), a single-passage token-overlap verifier at 0.8 withholds exact-quote
support 0.0 of the time, but withholds split-support claims (claim tokens
divided at a uniformly random point 1..7 between two passages, each checked
alone) at a rate between 0.60 and 0.85 (analytic 5/7), while its false-accept
rate on negation-form unsupported claims is 1.0.

Metric: /false_withhold_rate/by_class/split_support (expected 0.60-0.85).

Falsifier: split-support false-withhold rate outside 0.60-0.85, exact-quote
false-withhold rate above 0.0, or negation false-accept rate below 1.0.

Synthetic fixture; it shows what the stated assumptions imply, not any real
verifier.

## 2026-11-30T04:43:41Z paraphrase-sweep proposal:804fc0e1e64a32247831ea4133b25c4fab4e7234ebb3d36844dd00c0807d5344

Hypothesis: on 2000 seeded synthetic 8-token claims (seed 7) whose cited span
has each token independently replaced by a synonym with probability p, the 0.8
token-overlap single-passage verifier (accepts when at least 7 of 8 tokens
match) withholds a supported claim at rate P(Binomial(8,p) >= 2). At p = 0.25
the false-withhold rate lies between 0.55 and 0.72 (analytic 0.633), at p = 0.0
it is 0.0, and the rate crosses 0.5 between p = 0.20 and p = 0.25 on a 0.05 grid.

Metric: /paraphrase_sweep/false_withhold_rate_at_p_0_25 (expected 0.55-0.72).

Falsifier: false-withhold rate at p = 0.25 outside 0.55-0.72, nonzero at p = 0.0,
or a decrease anywhere along the p grid.

Synthetic fixture; it shows what the stated assumptions imply, not any real
verifier.

## 2026-11-30T05:52:46Z chunk-support proposal:150648998dded6bb684bf3892ae2c4a2bf54cb71d4dfb650b3b68d0ea466dffa

Hypothesis: on 2000 seeded synthetic claims (seed 7), each with an 8-token
supported span at a uniformly random offset in a 2048-token document, a
single-chunk support check (span must lie whole inside one chunk) finds support
for non-overlapping 64-token chunks at rate (64-7)/64 = 0.891; the rate is
non-decreasing in chunk size at fixed overlap (grid 32, 64, 128, 256 tokens;
overlap 0, 25, 50 percent), and 25 percent overlap lifts the 64-token rate to 1.0.

Metric: /citation_support/chunk_64_overlap_0/supported_rate (expected 0.86-0.92).

Falsifier: supported rate at chunk 64, overlap 0 outside 0.86-0.92, a decrease
in supported rate as chunk size grows at fixed overlap, or an overlap-25 rate at
chunk 64 below 1.0.

Synthetic fixture; it shows what the stated geometry implies, not any real
index or verifier.

## 2026-12-02T10:09:10Z verifier-spread proposal:1c3bf4b7015afbfe8bdc0c0d03b30556580b94c269eab30beb85abc17588f5e8

Hypothesis: on one fixed synthetic claim set with equal shares of exact-quote,
paraphrase, numeric-reformat, split-support and negation items (seed 7, 3000
claims), the measured unsupported rate differs by at least 0.20 between the
strictest verifier (exact span) and the most lenient of the other two families
(0.8 token overlap, idf-weighted overlap at 0.8), and pairwise agreement on the
unsupported label between the exact-span and overlap verifiers is below 0.85.
This differs from shipped 728 (one family, threshold sweep): the spread comes
from changing verifier family on identical claims.

Metric: /rates/unsupported_spread (expected 0.20-0.80).

Falsifier: a spread below 0.20 across the three families, or exact-vs-overlap
agreement of 0.85 or more.

Synthetic fixture; the per-position weights stand in for idf and are an
assumption, not a measured corpus statistic.

## 2026-12-02T10:32:39Z system-rank proposal:e815fa18a778e598fc2f5f694969cba7583552d8ac44238a94c48adf5f78f2d5

Hypothesis: on the supportforms fixture (seed 7, 3000 claims per system), system A
(70% exact quote, 30% negation; true unsupported share 0.30) and system B (20% exact
quote, 60% paraphrase, 20% negation; true unsupported share 0.20) are ordered A better
than B by the exact-span verifier (B minus A unsupported rate at least 0.4) but B better
than A by the 0.8 token-overlap verifier (negative gap), so verifier choice alone
reverses which system looks more citation-faithful, while the true ordering is B better.

Metric: /ranking/exact_span_gap_b_minus_a (expected 0.4-0.6; overlap_0_8 gap negative).

Falsifier: exact-span B-minus-A gap below 0.4, or the 0.8 overlap gap is not negative.

Synthetic fixture; the system mixes are assumptions, not measured RAG systems.

## 2026-12-02T13:42:51Z pinpoint-corruption proposal:c266b86c3c0b1635e09ebd96c17f51bc5b1b95a738937de7461fddbc389800b7

Hypothesis: on a synthetic fixture (2000 citations, seed 7, 20-sentence documents, claim
equal to the cited sentence, cited index 10, corrupted offset uniform on 1..5 with random
sign, all sentences distinct), a verifier accepting the cited sentence plus or minus 1
sentence rejects 0.8 of corrupted pinpoints, a plus or minus 2 window rejects 0.6, a
document-level verifier rejects 0.0 and an exact-pinpoint verifier rejects 1.0, so detection
falls monotonically as the tolerance window widens.

Metric: /pinpoint_corruption/window_1/detection_rate (expected about 0.80, range 0.76-0.84).

Falsifier: window_1 detection outside 0.76-0.84, a non-monotone ordering across windows
0, 1, 2 and document-level, or document-level detection above 0.0.

Synthetic fixture; the offset distribution is an assumption, not a measured corruption rate.

## 2026-12-02T14:07:17Z citation-faithfulness proposal:7b3059ec7595e07e8b4354dcbf769866e179bd5579589997801fc793e6425159

Hypothesis: on 2000 seeded synthetic citations (equal thirds true-source, entailing
distractor retaining each of 8 claim tokens with probability 0.9, irrelevant), a 0.8
token-overlap correctness check accepts all true-source citations and about 0.81 of
distractors, so the share of accepted citations that are unfaithful by construction is
about 0.45, while a mark-everything-correct baseline has 0.667.

Metric: /citations/correct_but_unfaithful_share (expected 0.40-0.50, analytic 0.448).

Falsifier: the measured share falls outside 0.40-0.50, or the check accepts fewer than
0.95 of true-source citations.

Synthetic fixture; the retention probability is an assumption, not a measured rate.

## 2026-12-04T17:00:37Z withhold-rules proposal:8b3f078ee73461739cf1c023852b86bb55d64a2f3098bd14c4f888114e6e7ce4

Hypothesis: on a synthetic fixture of 2000 claim-citation pairs (shares 0.5 supported,
0.25 partial, 0.25 unsupported; verifier-score means 0.8, 0.55, 0.2, sd 0.15; seed 7), a
binary rule withholding scores below 0.65 withholds 0.12 to 0.20 of supported claims; a
three-way rule (withhold below 0.35, flag 0.35 to 0.65, accept above) cuts that below 0.03;
and it leaves more unsupported claims unwithheld than the binary rule by at least 0.05 absolute.

Metric: /withhold_rules/binary/false_withhold_rate (expected 0.12-0.20; analytic 0.159).

Falsifier: binary false_withhold_rate outside 0.12-0.20, or three-way false_withhold_rate at
or above 0.03, or the three-way missed-unsupported rate exceeding the binary one by less than 0.05.

Synthetic fixture; Gaussian score model and class means are assumptions, not measured verifier output.

## 2026-12-04T17:53:46Z unanswerable-sweep proposal:ac7f8ca61aa96d74d6ae0881a5ad2400eb6dc903b9388d9b24bdde401ad1e81a

Hypothesis: on a synthetic fixture (4000 questions per unanswerable share, seed 7; answerable
questions carry a supported claim with verifier score mean 0.8, unanswerable ones an unsupported
claim with mean 0.2, sd 0.15, Gaussian), the 1728 binary withhold rule (threshold 0.65) has an
answerable false-withhold rate that stays flat across shares 0.05 to 0.50 (max minus min below
0.03), while the share of all withholds that are false falls from above 0.60 at share 0.05 to
between 0.10 and 0.18 at share 0.50.

Metric: /unanswerable_sweep/by_share/0.50/false_share_of_withholds (expected 0.10-0.18; analytic about 0.138).

Falsifier: false share of withholds at share 0.50 outside 0.10-0.18, or at share 0.05 at or below
0.60, or the answerable false-withhold range across shares at or above 0.03.

Synthetic fixture; the Gaussian score model and class means are assumptions, not measured verifier output.

## 2026-12-04T18:39:22Z shift-coverage proposal:59477d026b8159d75056a96c0274ac7381d51a3ffc46604f9621e6c487d5b9dd

Hypothesis: on a synthetic fixture (seed 7, 20000 calibration and 20000 test questions per shift, 60% correct answers, verifier score Normal(2,1) for correct and Normal(0,1) for wrong answers, split-conformal threshold for alpha=0.1 using the rule (wrong+1)/(accepted+1) <= alpha), the realised accepted-wrong rate with no shift is within 0.02 of alpha, and when the wrong-answer score mean is shifted up by 0.5 standard deviations at test time the realised accepted-wrong rate exceeds alpha by between 0.05 and 0.12, with the gap non-decreasing over the shift grid 0, 0.25, 0.5, 0.75, 1.0.

Metric: /shift/gap_at_delta_0_50 (expected 0.05-0.12; analytic about 0.08).

Falsifier: gap at delta 0.5 outside 0.05-0.12, or the unshifted gap more than 0.02 in absolute value, or the gap decreasing anywhere over the shift grid.

Synthetic fixture; the Gaussian score model, class shares and shift form are assumptions, not measured verifier output.

## 2026-12-04T18:50:20Z score-gap-sim proposal:a307b51e9dd0f3276505730cc7e1e41316f9729f202544cc479a4abb97f3cd5a

Hypothesis: on a synthetic fixture (seed 7, 20000 calibration and 20000 test queries per correlation, 50% answerable; per query a shared noise component with weight rho in {0,0.25,0.5,0.75,0.9} is added to the top-2 retrieval scores; answerable queries have a true passage with mean score 0.7 against a distractor mean 0.5, sd 0.1, unanswerable queries have two distractors with mean 0.5), withholding by gap at a threshold calibrated on the calibration split to an accepted-wrong rate of 0.05 gives higher answered coverage than max-score withholding calibrated to the same budget at rho=0.9, and the advantage (gap coverage minus max coverage) is non-decreasing over the rho grid up to noise 0.01.

Implementation choices fixed before the run: noise_i = 0.1 * (sqrt(rho) * z + sqrt(1-rho) * e_i), z shared and e_i independent standard normals, so rho is the correlation of the two scores; scores are sorted so rank 1 is the larger; threshold uses the rule (wrong+1)/(accepted+1) <= 0.05 on the calibration split; coverage is the share of answerable test queries answered.

Metric: /coverage_at_budget/gap_minus_max_at_rho_0_90 (expected 0.02-0.30).

Falsifier: gap_minus_max at rho=0.9 at or below 0.0 or above 0.30, or the realised accepted-wrong rate of either rule on the test split differing from 0.05 by more than 0.02, or the advantage decreasing by more than 0.01 anywhere over the rho grid.

Synthetic fixture; the Gaussian score model and correlation form are assumptions, not measured retriever output.

## 2026-12-04T18:58:40Z fdr-sim proposal:42b62825c3d6f867d174a8fad8c6d39fe31486d95ccfe6191a8b97d52ae8e2a9

Hypothesis: on a synthetic fixture (seed 7; 20000 calibration and 20000 test answers of 4 cited sentences each; each sentence unsupported with probability 0.3; verifier score Normal(0.7,0.15) if supported and Normal(0.5,0.15) if unsupported), keeping sentences by Benjamini-Hochberg at q=0.10 over empirical p-values (p=(1+#calibration unsupported scores >= s)/(n_unsup+1)) gives a realised false-discovery proportion among kept sentences on the test split between 0.02 and 0.04, below q=0.10, because BH controls FDR at about q times the unsupported share (0.3); and a single answer-level min-score threshold calibrated to the same 0.10 false-discovery budget on the calibration split keeps a smaller share of supported sentences than BH.

Implementation choices fixed before the run: BH is applied once over all test sentences pooled (m = 4 x 20000), keeping those with p at or below the largest k*q/m satisfying the step-up rule; the answer-level rule keeps an answer whole when the minimum of its four sentence scores is at or above a threshold, the lowest threshold on the calibration split whose kept sentences satisfy (unsupported+1)/(kept+1) <= 0.10; kept share of supported sentences is supported sentences kept divided by all supported sentences on the test split; false-discovery proportion is unsupported kept divided by kept.

Metric: /fdr_sim/bh_kept_false_discovery_proportion (expected 0.02-0.04).

Falsifier: BH kept false-discovery proportion below 0.02 or above 0.04, or the answer-level rule keeping a share of supported sentences at or above BH's.

Synthetic fixture; the Gaussian score model, independence of sentences within an answer and the unsupported share are assumptions, not measured verifier output.

## 2026-12-04T19:08:30Z ppv-sim proposal:9f21b138d1b2b9899f901a88711dce7e85ead64965f2acc4d9c36a1243a2311c

Hypothesis: with base rate 0.02 of unsupported citations, verifier TPR 0.90 and FPR 0.10 (n=200000, seed 7), a single-check withhold rule has a false-withhold share (supported answers among withheld) within 0.80-0.89, and requiring two independent checks to both flag lowers it to within 0.30-0.46.

Implementation choices fixed before the run: each of n answers is unsupported with the base rate; each check flags independently with probability TPR if unsupported and FPR if supported; the two-check rule withholds when both checks flag; false-withhold share is supported withheld divided by withheld. A base-rate grid {0.01, 0.02, 0.05, 0.1, 0.2, 0.3, 0.5} is also reported.

Metric: /two_check/false_withhold_share_at_low_base_rate (expected 0.30-0.46; analytic about 0.377). Single-check comparison at /single_check/false_withhold_share_at_low_base_rate (analytic about 0.845).

Falsifier: the two-check false-withhold share at base rate 0.02 falls outside 0.30-0.46, or is not below the single-check share.

Synthetic fixture; independence of the two checks and fixed TPR/FPR are assumptions, not measured verifier behaviour.

## 2026-12-04T19:12:38Z audit-size-sim proposal:31b9aeb1a10920eb4f41c457dd273163f67837c06a1c59db7849dd901cf28b0a

Hypothesis: with supported-citation verifier scores Normal(0.7,0.15), a keep-threshold set at the ceil(0.10*n)-th smallest of n=50 audited supported scores (seed 7, 4000 audit replicates, one held-out draw of 200000 supported scores) gives a share of replicates whose realised held-out recall is below the 0.90 target within 0.38-0.58 (analytic about 0.47); the shortfall rate falls below 0.20 only at n of 500 or more, and is not larger at n=500 than at n=50.

Implementation choices fixed before the run: audit sizes {20, 50, 100, 200, 500, 1000}; the threshold is the ceil(0.10*n)-th smallest audited score and the audit keeps scores at or above it; realised recall is the share of the held-out draw at or above the threshold; the audit recall interval is the two-sided 95% Clopper-Pearson interval of (kept audited)/n, reported as mean width per n. Normal draws use Box-Muller from Pcg64Mcg.

Metric: /summary/realised_recall_shortfall_rate_at_n50 (expected 0.38-0.58).

Falsifier: the shortfall rate at n=50 falls outside 0.38-0.58, or the shortfall rate at n=500 is not below that at n=50.

Synthetic fixture; the Gaussian score model and independence of audited and held-out scores are assumptions, not measured verifier output.

## 2026-12-04T19:17:00Z risk-coverage-sim proposal:591e847caf9b6125ca89c11926354af19a145a1766772911c3109c246ca659d8

Hypothesis: two synthetic verifier score distributions tuned to equal selective risk at 90% coverage (absolute difference under 0.002) still differ in AURC by at least 0.01 in absolute terms, and their risk-coverage curves cross at least once on the 50%-100% coverage grid, so a one-threshold comparison cannot rank them.

Implementation choices fixed before the run: n=200000 answers, unsupported share 0.2; shape A has supported scores Normal(2,1) and unsupported Normal(0,1); shape B has unsupported Normal(0,1) and a supported mixture of 0.7 Normal(m,1) and 0.3 Normal(0,2.5^2), with m found by bisection (60 steps, m in [0,6]) so empirical risk at 90% coverage matches shape A's. Risk at coverage c is the unsupported share among the top ceil(c*n) scores. AURC is the mean risk over coverage 0.01,0.02,...,1.00. Crossings are sign changes of the risk difference over coverage 0.50,0.51,...,1.00 (ignoring differences under 1e-9).

Metric: /risk_coverage_sim/aurc_gap_abs (expected 0.01-0.08).

Falsifier: aurc_gap_abs below 0.01, or the curves never cross on the grid, or the risk at 90% coverage differs by 0.002 or more after tuning.

Synthetic fixture; Gaussian shapes, the mixture weights and the unsupported share are assumptions, not measured verifier output.

### 2026-12-04T19:17:20Z amendment to risk-coverage-sim (same proposal hash)

A first run of the above design wrote results/1756-risk-coverage-sim.json with tuning failed: m reached its upper bound 6.0 and the risk gap at 90% coverage was 0.0709, so the tuning precondition was not met. That output is discarded and overwritten by the rerun. Design change fixed before the rerun: tail weight 0.3 becomes 0.1, and m is searched in [0,10]. Hypothesis, metric, expected range and falsifier are unchanged.

### 2026-12-04T19:17:35Z second amendment to risk-coverage-sim (same proposal hash)

The rerun with tail weight 0.1 also failed tuning: m reached its bound 10.0 and the risk gap at 90% coverage was 0.0242 (aurc_gap_abs 0.0091 there, not a valid result). Design change fixed before the next run: tail weight 0.1 becomes 0.03. Hypothesis, metric, expected range and falsifier unchanged; the output file is overwritten.

## 2026-12-04T19:41:45Z two-verifier-sim proposal:981cef5419667662c7283bf6b15c98eaba8282e6bc3ebdb6a9aec4957ef4237c

Hypothesis: with 20% unsupported claims, two verifiers each with score means +1 (supported) and -1 (unsupported), unit-variance noise, keep threshold 0 and noise correlation 0.8 (200000 claims, seed 7), the kept-set unsupported rate under withhold-if-either minus that under withhold-if-both lies between -0.035 and -0.018; the absolute gap at correlation 0.0 is larger than at 0.8; and withhold-if-either withholds a larger share of supported claims than withhold-if-both at every correlation in {0.0, 0.4, 0.8}.

Implementation choices fixed before the run: noise_i = sqrt(rho)*c + sqrt(1-rho)*e_i with c, e_1, e_2 independent standard Normal (Box-Muller from Pcg64Mcg); a claim is kept when the rule does not withhold; withhold-if-either withholds when either score is below 0, withhold-if-both only when both are below 0; kept-set unsupported rate is unsupported among kept; withheld supported share is supported claims withheld over all supported claims. Correlation grid {0.0, 0.4, 0.8}, same claims drawn per correlation from one seeded stream.

Metric: /union_minus_intersection/kept_unsupported_rate_gap (expected -0.035 to -0.018, at correlation 0.8).

Falsifier: gap outside [-0.035, -0.018] at correlation 0.8, or absolute gap at correlation 0.0 not larger than at 0.8, or withhold-if-either not withholding more supported claims at some tested correlation.

Synthetic fixture; Gaussian scores and the shared-noise model are assumptions, not measured verifier output.

## 2026-12-04T21:10:43Z deletion-leak-sim proposal:6f019d70733de8b7a83e927f5ce29006f37bfc50bcd75d53d398f710e86b55fe

Hypothesis: in a synthetic index where each query visits 8 items drawn uniformly (with replacement) from 10000, returns the top 5 visited items after tombstoned items are filtered out, and a fraction f of items is tombstoned, a result-only deletion audit (flags a query if a returned item is tombstoned) flags 0.0 of 2000 queries, while a path audit (flags a query if any visited item is tombstoned) flags at least 0.99 of them at f = 0.70, so the touch-minus-result gap is at least 0.99; the gap is monotone nondecreasing over f in {0.5, 0.6, 0.7, 0.8, 0.9}.

Implementation choices fixed before the run: tombstoned set is the first round(f*10000) item ids of a seeded permutation; the same 2000 queries (visit lists) are reused across f from one seeded Pcg64Mcg stream; seed 7.

Metric: /summary/touch_rate_minus_result_rate_at_f_0_70 (expected 0.99-1.0).

Falsifier: gap below 0.99 at f = 0.70, or a gap that decreases between adjacent grid fractions.

Synthetic fixture; the result-only rate is zero by construction of the filter, so this quantifies only the size of the path-audit signal under a uniform-visit assumption, not any real index.

## 2026-12-04T22:50:59Z link-failure-sim proposal:bc64b2b8ce947478b2a6b9c20e70e102d4f90e4ca010f8421e92ec53df532f6c

Hypothesis: on a synthetic fixture of 3000 correct answers (seed 7), each with one citation link whose fetch fails independently per attempt at rate q = 0.10, a withhold-on-failure verifier without re-check loses at least 0.09 of correct answers, and a single re-check cuts that loss to at most 0.02.

Implementation choices fixed before the run: one link per answer; an attempt fails if a seeded uniform draw is below q; no re-check withholds on the first failure; one re-check withholds only when the first and second attempts both fail. Grid q in {0.05, 0.10, 0.20}, same uniform draws (two per answer) reused across q from one Pcg64Mcg stream.

Metric: /link_failure_sim/lost_correct_share_no_recheck_at_q_0_10 (expected 0.09-0.11).

Falsifier: no-re-check lost share at q = 0.10 outside 0.09-0.11, or one-re-check share above 0.02.

Synthetic fixture; independence of failures across attempts is an assumption, not a measured link-failure rate.

## 2026-12-04T23:10:19Z link-multi-sim proposal:ba19fb33bd1496369b0576a8e0c2ae56f96c56f0d07172466116b8313a9b2bc3

Hypothesis: on 20000 synthetic correct answers (seed 7), each with n independent citation links failing at rate q, a strict gate (withhold if any link fails) withholds at least 0.39 and at most 0.43 of answers at q = 0.10 and n = 5; the lenient gate (withhold if two or more links fail) withholds at most 0.10 at the same point; the strict share is monotone nondecreasing in both q and n over the grid.

Implementation choices fixed before the run: grid q in {0.05, 0.08, 0.10, 0.14, 0.18}, n in 1..=10; one seeded Pcg64Mcg stream of 10 uniform draws per answer reused across the grid; a link fails if its draw is below q (first n draws used).

Metric: /link_multi_sim/strict_withhold_share_at_q_0_10_n_5 (expected 0.39-0.43).

Falsifier: strict share at q=0.10, n=5 outside 0.39-0.43, or lenient share above 0.10 at that point, or non-monotone strict share on the grid.

Synthetic fixture; independence of link failures is an assumption, not a measured rate.

## 2026-12-04T23:16:01Z withhold-floor-sim proposal:b5c70333678230d97e50171389749c2c848da95e00306e4fe7aa02c51864a5c0

Hypothesis: on 20000 synthetic answers (seed 7, unsupported share 0.2, verifier miss rate on unsupported answers fixed at 0.10), a verifier with false-reject rate 0.30 withholds 0.29-0.31 of supported answers and delivers 0.017-0.023 of all answers as unsupported; an always-withhold responder has the lowest unsupported-delivered share on the grid (0.0) and a net-useful score (supported delivered minus unsupported delivered, per answer) of 0.0, below every verifier with false-reject rate at or under 0.50.

Implementation choices fixed before the run: two uniform draws per answer from one Pcg64Mcg stream (first below 0.2 marks unsupported; second compared with the miss rate or the false-reject rate); grid of false-reject rate in {0.0, 0.1, 0.2, 0.3, 0.4, 0.5, 0.6, 0.8}.

Metric: /withhold_floor/false_withhold_share_at_reject_0_30 (expected 0.29-0.31).

Falsifier: false-withhold share at 0.30 outside 0.29-0.31, or unsupported-delivered share there outside 0.017-0.023, or the floor not lowest in unsupported-delivered share, or its net-useful not below every verifier with reject rate at or under 0.50.

Synthetic fixture; independent verifier errors are an assumption, not a measured rate.

## 2026-12-06T05:43:50Z verifier-agreement proposal:a03002e424d8860b21c19a44c4388271c0118462e23303bde255e5bca5af423b

Hypothesis: with 20000 synthetic citations per cell (seed 7), a per-item replaced-token share uniform over 0..8 of 8 tokens for unsupported items, 0.1 per-token paraphrase noise on supported items, and flag rules overlap<0.8 versus overlap<0.5, the Jaccard agreement of the two flag sets at planted rate 0.5 is between 0.40 and 0.52 (analytic expectation about 0.46), well below 1 although both verifiers see identical items.

Metric: /negative_agreement/0.5/agreement (expected 0.40-0.52).

Falsifier: agreement at planted rate 0.5 outside 0.40-0.52, or at least 0.9.

Synthetic fixture; the replacement model is an assumption, not a measured rate.

## 2026-12-06T06:10:10Z surface-forms proposal:d69ec4a7e1465b09a9a981e364f433bfb8e5642d6403b4c98fec8f8c57c0c01e

Hypothesis: with 2000 synthetic supported claims per class (seed 7), each of 8 tokens of the cited span changed at probability 0.25 by the class's surface change (letter case, attached punctuation, unicode non-breaking space, hyphenation, thousands separator), a raw whitespace-split 0.8 token-overlap verifier falsely withholds between 0.55 and 0.72 of items in every surface class (binomial: at least 2 of 8 tokens changed), while the normalising verifier withholds 0.0 of them in every class.

Metric: /per_class/case/raw/false_withhold_rate (expected 0.55-0.72).

Falsifier: raw case-class false-withhold rate outside 0.55-0.72, or any normalised class rate above 0.0.

Synthetic fixture; independent per-token changes are an assumption, not a measured rate.

## 2026-12-06T06:19:10Z claim-length proposal:ef1fe39d134f25ae5d912a64ebfbb1718992e4c78053a914701b0f1928e31a44

Hypothesis: at a fixed per-token replacement probability of 0.10 (2000 synthetic supported claims per length, seed 7), the 0.8 token-overlap verifier's false-withhold rate is not constant in claim length because the match threshold is a ceiling: it is about 0.34 at 4 tokens, about 0.19 at 8, and about 0.068 at 16 tokens, so a blind-spot rate measured at one claim length does not transfer to another.

Metric: /claim_length/by_length/l16/false_withhold_rate (expected 0.055-0.085).

Falsifier: the 16-token rate outside 0.055-0.085, or the rate at 4 tokens not above the rate at 8 tokens, which is not above the rate at 16 tokens.

Synthetic fixture; independent per-token replacement is an assumption, not a measured rate.

## 2026-12-06T07:49:22Z distractor-ladder proposal:b1db92b954ec4119efd4c2ff8ee74ec29cb0b053deceb204ade943d3e599deb6

Hypothesis: on a synthetic fixture (seed 7, 20000 questions per rung, 6 question tokens; the gold passage matches each token with probability 0.7, each planted distractor with probability 0.5; a stub reader cites the passage with the highest token overlap, ties broken uniformly at random), the share of answers citing a distractor rises monotonically over rungs of 0, 1, 2 and 4 distractors and at 4 distractors lies between 0.50 and 0.75, below the uniform random-citation floor of 0.80.

Metric: /ladder/distractor_citation_rate_at_max_rung (expected 0.50-0.75).

Falsifier: the rate at 4 distractors outside 0.50-0.75, or any rung's rate not above the previous rung's, or the rate at 4 distractors at or above 0.80.

Synthetic fixture; independent per-token matches are an assumption, not a measured retriever behaviour.

## 2026-12-06T08:45:48Z split-evidence proposal:7a9d240d02b84b54d4a42cc32e54d9e5232d13429ec7f0fb20ba1e08998d90d2

Hypothesis: on a synthetic fixture (seed 7, 2000 supported claims, 8 cited tokens each placed independently in passage A or B with probability 0.5), a per-passage 0.8 token-overlap verifier falsely withholds between 0.90 and 0.96 of claims (accepted only if at least 7 of 8 tokens land in one passage), while a joint-passage verifier over the concatenation withholds 0.0.

Metric: /per_type/split_evidence/per_passage/false_withhold_rate (expected 0.90-0.96).

Falsifier: the per-passage rate outside 0.90-0.96, or the joint-passage rate above 0.0.

Synthetic fixture; independent placement of tokens is an assumption, not a measured retriever behaviour.

## 2026-12-06T10:15:17Z target-withhold proposal:69fc299fb2defb387837c4cb58d07e2b82b66b54828a58b0963ee1d939260521

Hypothesis: with equal-variance Gaussian verifier scores, 20000 answerable and 20000 unanswerable synthetic questions (seed 7), and the threshold set at the empirical quantile where 0.133 of unanswerable questions are accepted, the false-withhold share of answerable questions is about 0.187 at separation d'=2.0, about 0.54 at d'=1.0 and about 0.03 at d'=3.0, and the d'=2.0 value is above 0.15.

Metric: /summary/false_withhold_share_at_target_dprime_2_0 (expected 0.165-0.21).

Falsifier: a false-withhold share at d'=2.0 outside 0.165-0.21, or a non-monotone decrease across d' in {1.0, 1.5, 2.0, 2.5, 3.0}.

Synthetic fixture; Gaussian equal-variance scores are an assumption, not a measured verifier behaviour.
