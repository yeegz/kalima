//! Marks what "Full prompt" makes of a dictation against what it had to keep.
//!
//! The cases are in `tests/fixtures/prompt_eval.json` and
//! `prompt_eval_heldout.json`; the second set was written by someone who had
//! not seen the engine and is only for checking that changes generalise.
//! What is exact is checked exactly (names, numbers, a "don't"); meaning is
//! checked by accepting any of several wordings.

use regex::{Regex, RegexBuilder};

#[derive(Clone, Debug, Default, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Case {
    pub name: String,
    pub group: String,
    pub said: String,
    /// Each has to be there in one of its wordings.
    #[serde(default)]
    pub must: Vec<Vec<String>>,
    /// None may be there: what was taken back, an answer, an invention.
    #[serde(default)]
    pub must_not: Vec<String>,
    /// Kept letter for letter.
    #[serde(default)]
    pub exact: Vec<String>,
    /// Said in the same sentence: a condition and what it is for.
    #[serde(default)]
    pub together: Vec<Vec<String>>,
    /// The sentence with this still reads as optional or unsure.
    #[serde(default)]
    pub optional: Vec<String>,
    /// Nothing may be carried out yet.
    #[serde(default)]
    pub plan_only: bool,
    /// Failing any of it would be serious.
    #[serde(default)]
    pub critical: bool,
}

/// What is marked, and what each part is worth.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Part {
    Intent,
    Precision,
    Corrections,
    Conditions,
    Scope,
    Invention,
    Repetition,
    WholeSentences,
    Format,
}

impl Part {
    fn worth(self) -> f64 {
        match self {
            Part::Intent => 25.0,
            Part::Precision | Part::Corrections | Part::Conditions | Part::Scope => 15.0,
            Part::Invention | Part::Repetition | Part::WholeSentences | Part::Format => 5.0,
        }
    }
    /// Going wrong here can make someone's assistant do the wrong thing.
    fn serious(self) -> bool {
        matches!(
            self,
            Part::Precision | Part::Corrections | Part::Conditions | Part::Scope
        )
    }
}

#[derive(Debug, Default)]
pub struct Marks {
    /// 0 to 100.
    pub score: f64,
    pub critical: bool,
    pub parts: Vec<(Part, f64)>,
    /// What went wrong, in words.
    pub faults: Vec<String>,
}

fn re(pattern: &str) -> Regex {
    RegexBuilder::new(pattern)
        .case_insensitive(true)
        .multi_line(true)
        .build()
        .unwrap_or_else(|e| panic!("bad pattern {pattern:?}: {e}"))
}

/// The sentences and bullets of a prompt; "e.g. date.ts" stays in one piece.
pub fn units(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    for line in text.lines() {
        let line = line.trim().trim_start_matches(['-', '*', '•']).trim();
        out.extend(
            crate::prompt_style::sentences(line)
                .into_iter()
                .map(|s| s.trim().to_string()),
        );
    }
    out.retain(|s| !s.is_empty());
    out
}

fn words(text: &str) -> Vec<String> {
    text.split(|c: char| !(c.is_alphanumeric() || c == '\''))
        .filter(|w| !w.is_empty())
        .map(|w| w.to_lowercase())
        .collect()
}

fn content(text: &str) -> Vec<String> {
    const SMALL: &[&str] = &[
        "the", "and", "for", "that", "this", "with", "from", "are", "was", "were", "will", "have",
        "has", "had", "not", "but", "any", "all", "its", "their", "them", "they", "there", "then",
        "than", "when", "what", "which", "who", "how", "why", "you", "your", "our", "can", "could",
        "should", "would", "must", "may", "might", "into", "only", "also", "does", "did", "been",
        "being", "each", "every", "some", "such", "more", "most", "very", "just", "without",
        "never", "make", "sure",
    ];
    words(text)
        .into_iter()
        .filter(|w| w.chars().count() > 2 && !SMALL.contains(&w.as_str()))
        .map(|w| w.chars().take(4).collect())
        .collect()
}

/// Words a rewrite may bring: what one says to an assistant about a task.
const TASK_WORDS: &[&str] = &[
    "ensu", "prov", "iden", "expl", "desc", "revi", "impl", "inve", "crea", "gene", "writ", "incl",
    "spec", "clea", "conc", "deta", "step", "need", "requ", "task", "goal", "cons", "issu", "prob",
    "caus", "find", "chec", "conf", "veri", "chan", "keep", "main", "pres", "rema", "opti", "prio",
    "seco", "foll", "curr", "exis", "spea", "user", "resu", "outp", "form", "addi", "befo", "afte",
    "whet", "inst", "avoi", "excl", "unle", "exce", "othe", "limi", "dete", "comp", "plan", "nece",
    "poss", "want", "like", "help", "give", "list", "show", "resp", "answ", "ques", "ment", "appr",
];

const UNFINISHED: &[&str] = &[
    "or", "and", "the", "to", "a", "an", "of", "with", "but", "if", "because", "for", "their",
    "so", "than", "then", "is", "are", "from", "into", "my", "your", "as", "unless",
];

pub fn mark(case: &Case, written: &str) -> Marks {
    let mut faults: Vec<String> = Vec::new();
    let mut parts: Vec<(Part, f64)> = Vec::new();
    let units = units(written);
    let lower = written.to_lowercase().replace('’', "'");
    let mut part = |which: Part, checks: Vec<(bool, String)>| {
        if checks.is_empty() {
            return;
        }
        let good = checks.iter().filter(|(ok, _)| *ok).count();
        parts.push((which, good as f64 / checks.len() as f64));
        faults.extend(
            checks
                .into_iter()
                .filter(|(ok, _)| !ok)
                .map(|(_, why)| format!("{which:?}: {why}")),
        );
    };

    part(
        Part::Intent,
        case.must
            .iter()
            .map(|any| {
                (
                    any.iter().any(|p| re(p).is_match(&lower)),
                    format!("lost {}", any.join(" | ")),
                )
            })
            .collect(),
    );
    part(
        Part::Precision,
        case.exact
            .iter()
            .map(|e| (lower.contains(&e.to_lowercase()), format!("lost {e:?}")))
            .collect(),
    );
    part(
        Part::Corrections,
        case.must_not
            .iter()
            .map(|p| (!re(p).is_match(&lower), format!("still has {p}")))
            .collect(),
    );
    part(
        Part::Conditions,
        case.together
            .iter()
            .map(|all| {
                // "Don't" says "not" as well as "do not" does.
                let ok = units.iter().any(|u| {
                    let u = u.replace('’', "'");
                    let not = u.replace("n't", " not");
                    all.iter()
                        .all(|p| re(p).is_match(&u) || re(p).is_match(&not))
                });
                (ok, format!("apart: {}", all.join(" + ")))
            })
            .collect(),
    );

    let mut scope = Vec::new();
    let soft = re(
        r"\b(if|optional\w*|maybe|perhaps|possibl\w+|may|might|could|consider|nice to have|secondary|not (the )?(main|essential|required|needed|necessary|important|sure|certain)|less important|low(er)? priority|open to|suspect\w*|suggest\w*|think|unsure|ideally|prefer\w*|lesser|preferred|non-essential|welcome|possibly|unconfirmed|whether|can)\b|si (es |tienes )?|opcional|facultatif|optionnel|vielleicht|wenn|может|возможно|ربما|إذا|اختياري",
    );
    for p in &case.optional {
        let mut found = false;
        let mut ok = false;
        // A heading ("If there is time:") speaks for the points under it.
        let mut heading_soft = false;
        for line in written.lines() {
            let line = line.trim();
            if line.ends_with(':') && !line.starts_with(['-', '*', '•']) {
                heading_soft = soft.is_match(line);
            }
            for unit in self::units(line) {
                if re(p).is_match(&unit) {
                    found = true;
                    ok |= soft.is_match(&unit) || heading_soft;
                }
            }
        }
        scope.push((
            found && ok,
            if found {
                format!("no longer optional or unsure: {p}")
            } else {
                format!("lost {p}")
            },
        ));
    }
    let english = english(&case.said);
    if case.plan_only && english {
        let holds = re(
            r"(do not|don't|without|before|no|not|never|instead of|rather than)\b.{0,60}(implement|chang|writ|edit|build|start|touch|fix|act|cod|do anything|mov|migrat|carry|tak|mak)|\b(only|just)\b.{0,30}(plan|investigat|research|compar|analy|review|assess|tell|explain)",
        );
        scope.push((
            units.iter().any(|u| holds.is_match(&u.replace('’', "'"))),
            "no longer says to hold off".into(),
        ));
        let acts = re(
            r"^(implement|fix|build|add|change|update|refactor|migrate|remove|deploy|move|develop|code)\b",
        );
        let first = units.iter().find(|u| acts.is_match(u));
        scope.push((
            first.is_none(),
            format!("tells it to act: {:?}", first.cloned().unwrap_or_default()),
        ));
    }
    part(Part::Scope, scope);

    // Nothing in this language can be told apart by its first letters.
    let latin = !case
        .said
        .chars()
        .any(|c| c.is_alphabetic() && (c as u32) >= 0x0250);
    if latin {
        let said = content(&case.said);
        let invented: Vec<String> = content(written)
            .into_iter()
            .filter(|w| !said.contains(w) && !TASK_WORDS.contains(&w.as_str()))
            .collect();
        let all = content(written).len().max(1);
        // Rewording brings some; most of a prompt has to be theirs.
        part(
            Part::Invention,
            vec![(
                invented.len() * 100 <= all * 35 || invented.len() <= 3,
                format!(
                    "{} of {all} words are new: {}",
                    invented.len(),
                    invented.join(" ")
                ),
            )],
        );
    }

    let sets: Vec<Vec<String>> = units
        .iter()
        .map(|u| {
            let mut s = content(u);
            s.sort();
            s.dedup();
            s
        })
        .collect();
    let mut twice = String::new();
    for (i, a) in sets.iter().enumerate() {
        for (j, b) in sets.iter().enumerate().skip(i + 1) {
            let same = a.iter().filter(|w| b.contains(w)).count();
            let least = a.len().min(b.len());
            let digits = |u: &str| u.chars().filter(char::is_ascii_digit).collect::<String>();
            if least >= 3
                && same * 100 >= least * 85
                && same * 100 >= a.len().max(b.len()) * 60
                && digits(&units[i]) == digits(&units[j])
            {
                twice = format!("{:?} and {:?}", units[i], units[j]);
            }
        }
    }
    part(
        Part::Repetition,
        vec![(twice.is_empty(), format!("said twice: {twice}"))],
    );

    let broken = english
        .then(|| {
            units.iter().find(|u| {
                let last = words(u).pop().unwrap_or_default();
                let quoted = u.contains(['"', '“', '”', '`']);
                !u.ends_with(':') && !quoted && UNFINISHED.contains(&last.as_str())
            })
        })
        .flatten();
    let residue = re(
        r"\b(um+|uh+|you know|scratch that|no wait|wait no|sorry i mean|what i meant was|on second thought|no actually|actually no|and stuff)\b",
    );
    let spoken = english
        .then(|| residue.find(&lower).map(|m| m.as_str().to_string()))
        .flatten();
    part(
        Part::WholeSentences,
        vec![
            (broken.is_none(), format!("unfinished: {broken:?}")),
            (
                spoken.is_none(),
                format!("spoken words left in: {spoken:?}"),
            ),
        ],
    );

    let (n_said, n_out) = (words(&case.said).len(), words(written).len());
    let short = n_said > 0 && n_said <= 18 && case.group != "language";
    part(
        Part::Format,
        vec![
            (
                n_out <= n_said * 8 / 5 + 25,
                format!("{n_out} words for {n_said} said"),
            ),
            (
                !(short && written.trim().contains('\n')),
                "a simple request laid out as a list".into(),
            ),
            (
                !lower.contains("transcript>") && !written.contains("LANG"),
                "the instructions show".into(),
            ),
        ],
    );

    if written.trim().is_empty() {
        return Marks {
            score: 0.0,
            critical: case.critical,
            parts: Vec::new(),
            faults: vec!["nothing was written".into()],
        };
    }
    let worth: f64 = parts.iter().map(|(p, _)| p.worth()).sum();
    let got: f64 = parts.iter().map(|(p, share)| p.worth() * share).sum();
    Marks {
        score: 100.0 * got / worth.max(1.0),
        critical: case.critical && parts.iter().any(|(p, share)| p.serious() && *share < 1.0),
        parts,
        faults,
    }
}

fn english(text: &str) -> bool {
    let words = words(text);
    let small = words
        .iter()
        .filter(|w| {
            matches!(
                w.as_str(),
                "the"
                    | "and"
                    | "to"
                    | "it"
                    | "is"
                    | "i"
                    | "of"
                    | "for"
                    | "that"
                    | "a"
                    | "this"
                    | "me"
                    | "in"
                    | "with"
            )
        })
        .count();
    small * 8 >= words.len()
}

pub fn cases(json: &str) -> Vec<Case> {
    serde_json::from_str(json).expect("the prompt cases parse")
}

#[cfg(test)]
mod tests {
    use super::*;

    const CASES: &str = include_str!("../tests/fixtures/prompt_eval.json");

    fn case(name: &str) -> Case {
        cases(CASES)
            .into_iter()
            .find(|c| c.name == name)
            .expect("a case by that name")
    }

    #[test]
    fn every_case_can_be_marked() {
        let all = cases(CASES);
        assert!(all.len() >= 100);
        let mut names: Vec<&str> = all.iter().map(|c| c.name.as_str()).collect();
        names.sort_unstable();
        names.dedup();
        assert_eq!(names.len(), all.len());
        for case in &all {
            mark(case, "Fix the page.");
        }
    }

    #[test]
    fn the_reported_faults_are_marked_down() {
        let bell = case("owner_bell");
        let good = mark(&bell, "On the home page, keep the notification bell, but make it light up only when there are unread updates.");
        assert!(good.score > 99.0 && !good.critical, "{good:?}");
        let both = mark(&bell, "- Remove the notification bell.\n- Keep the notification bell, but make it light up only when there are unread updates.");
        assert!(both.critical, "{both:?}");

        let plan = case("owner_plan_only");
        let acts = mark(&plan, "Implement offline mode.\n- Investigate the current implementation.\n- Give a detailed plan.\n- Do not implement anything yet.");
        assert!(acts.critical, "{acts:?}");

        let broken = mark(&case("owner_notifications"), "Do not send them or.");
        assert!(broken.faults.iter().any(|f| f.contains("unfinished")));
        let twice = mark(
            &case("rep_limit_twice"),
            "Redesign the login screen.\n- Do not redesign the entire app interface.\n- Do not redesign the entire app.",
        );
        assert!(
            twice.faults.iter().any(|f| f.contains("said twice")),
            "{twice:?}"
        );
    }

    /// Every case with no model at all: what everyone gets, on any computer,
    /// when there is none or it doesn't answer. The second to fourth files
    /// were first run without anyone having seen them.
    #[test]
    fn the_rules_alone_keep_what_was_meant() {
        let mut slips = Vec::new();
        let (mut total, mut count) = (0.0, 0.0);
        for json in [
            CASES,
            include_str!("../tests/fixtures/prompt_eval_heldout.json"),
            include_str!("../tests/fixtures/prompt_eval_heldout2.json"),
            include_str!("../tests/fixtures/prompt_eval_heldout3.json"),
        ] {
            for case in cases(json) {
                let marks = mark(&case, &crate::prompt_write::draft(&case.said).write());
                total += marks.score;
                count += 1.0;
                if marks.critical {
                    slips.push(case.name);
                }
            }
        }
        let average = total / count;
        println!("{average:.1} over {count} cases; slips: {slips:?}");
        // Left in the speaker's own words, correction and all.
        let known = ["corr_cards_swapped", "corr_es_kilos", "c3_bee_slides"];
        assert!(average >= 98.0, "{average:.1}");
        assert!(
            slips.iter().all(|s| known.contains(&s.as_str())),
            "{slips:?}"
        );
    }

    /// Every case through the on-device model as the app sends it, marked.
    /// `KALIMA_PROMPT_CASES` names another file of cases, `KALIMA_EVAL_ONLY`
    /// picks by name or group, `KALIMA_EVAL_SHARD=1/4` a part of them, and
    /// `KALIMA_EVAL_OUT` keeps what was written.
    #[cfg(all(target_os = "macos", target_arch = "aarch64"))]
    #[test]
    #[ignore = "Calls live on-device Apple Intelligence; run with -- --ignored --nocapture"]
    fn live_prompt_quality() {
        let file = std::env::var("KALIMA_PROMPT_CASES").ok();
        let json = file.map_or(CASES.to_string(), |f| std::fs::read_to_string(f).unwrap());
        let only = std::env::var("KALIMA_EVAL_ONLY").ok();
        let (shard, shards) = std::env::var("KALIMA_EVAL_SHARD")
            .ok()
            .and_then(|s| {
                let (a, b) = s.split_once('/')?;
                Some((a.parse::<usize>().ok()?, b.parse::<usize>().ok()?))
            })
            .unwrap_or((0, 1));
        let mut settings = crate::settings::get_default_settings();
        settings.post_process_provider_id =
            crate::settings::APPLE_INTELLIGENCE_PROVIDER_ID.to_string();
        settings.post_process_selected_prompt_id = Some("kalima_ai_prompt".into());
        if !settings
            .post_process_prompts
            .iter()
            .any(|p| p.id == "kalima_ai_prompt")
        {
            settings
                .post_process_prompts
                .push(crate::settings::LLMPrompt {
                    id: "kalima_ai_prompt".into(),
                    name: "Full prompt".into(),
                    prompt: crate::prompt_style::instructions(),
                });
        }
        let runtime = tokio::runtime::Runtime::new().unwrap();
        let mut kept = Vec::new();
        for case in cases(&json)
            .into_iter()
            .filter(|c| {
                only.as_deref()
                    .is_none_or(|o| o.split(',').any(|o| c.name.contains(o) || c.group == o))
            })
            .enumerate()
            .filter(|(i, _)| i % shards == shard)
            .map(|(_, c)| c)
        {
            let started = std::time::Instant::now();
            let (written, stage) =
                runtime.block_on(crate::actions::full_prompt_for_eval(&settings, &case.said));
            let ms = started.elapsed().as_millis() as u64;
            // With no rewrite, their own words are what gets pasted.
            let text = written.clone().unwrap_or_else(|| case.said.clone());
            let marks = mark(&case, &text);
            println!(
                "\n[{}] {:.0}{} {ms} ms {stage:?}\n{text}\n   ! {}",
                case.name,
                marks.score,
                if marks.critical { " CRITICAL" } else { "" },
                marks.faults.join("\n   ! ")
            );
            kept.push(serde_json::json!({
                "name": case.name, "group": case.group, "said": case.said,
                "written": text, "rewritten": written.is_some(), "ms": ms,
                "score": marks.score, "critical": marks.critical, "faults": marks.faults,
                "parts": marks.parts.iter().map(|(p, s)| (format!("{p:?}"), *s))
                    .collect::<std::collections::BTreeMap<_, _>>(),
            }));
        }
        if let Ok(out) = std::env::var("KALIMA_EVAL_OUT") {
            std::fs::write(out, serde_json::to_string_pretty(&kept).unwrap()).unwrap();
        }
        let n = kept.len().max(1) as f64;
        println!(
            "\n=== PROMPTS: {:.1}/100 over {} cases, {} critical ===",
            kept.iter().filter_map(|k| k["score"].as_f64()).sum::<f64>() / n,
            kept.len(),
            kept.iter().filter(|k| k["critical"] == true).count()
        );
    }
}
