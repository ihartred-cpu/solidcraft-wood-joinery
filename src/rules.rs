//! The rules of "Repeat a joint": which joint each pair of boards gets, by the boards' names.
//!
//! One line of text, `names = joint; names = joint`: "nailer = none; end = Dowels; * = Screws".
//! A rule is for a pair when either board's name matches one of its names, and the first such
//! rule wins. A name matches when the board's name holds it, in any case; with a `*` in it, it
//! stands for the whole name, `*` being any text. The joint is left as written, for the caller
//! to find in the design; `none` gives the pair no joint.

#[derive(Debug, PartialEq, Eq)]
pub struct Rule {
    /// The rule as written, to name it in a message.
    pub text: String,
    patterns: Vec<String>,
    /// The joint the pair gets, or `None` for no joint.
    pub joint: Option<String>,
}

impl Rule {
    pub fn matches(&self, board: &str) -> bool {
        let name = board.to_lowercase();
        self.patterns.iter().any(|p| matches(p, &name))
    }
}

/// The rules of a line of text, separated by `;` or by line breaks. No rule in an empty text.
pub fn parse(text: &str) -> Result<Vec<Rule>, String> {
    let mut rules = Vec::new();
    for part in text.split([';', '\n']).map(str::trim).filter(|p| !p.is_empty()) {
        let bad = || format!("`{part}` is not a rule: write board names = joint, as in nailer = none");
        let (names, joint) = part.split_once('=').ok_or_else(bad)?;
        let patterns: Vec<String> = names.split(',').map(|n| n.trim().to_lowercase()).filter(|n| !n.is_empty()).collect();
        let joint = joint.trim();
        if patterns.is_empty() || joint.is_empty() {
            return Err(bad());
        }
        let none = ["none", "aucun"].iter().any(|n| joint.eq_ignore_ascii_case(n));
        rules.push(Rule { text: part.to_owned(), patterns, joint: (!none).then(|| joint.to_owned()) });
    }
    Ok(rules)
}

/// The first rule that is for the pair of boards `a` and `b`.
pub fn first(rules: &[Rule], a: &str, b: &str) -> Option<usize> {
    rules.iter().position(|r| r.matches(a) || r.matches(b))
}

/// `name` against `pattern`, both in lowercase.
fn matches(pattern: &str, name: &str) -> bool {
    let mut parts = pattern.split('*');
    let start = parts.next().unwrap_or_default();
    let Some(end) = parts.next_back() else { return name.contains(pattern) };
    let Some(mut rest) = name.strip_prefix(start).and_then(|r| r.strip_suffix(end)) else { return false };
    for part in parts {
        match rest.find(part) {
            Some(at) => rest = &rest[at + part.len()..],
            None => return false,
        }
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rules_are_read_from_one_line() {
        let rules = parse(" Nailer, cleat = none ; end=Dowels: Bottom / Left;\n* = Screws; ").unwrap();
        let joints: Vec<Option<&str>> = rules.iter().map(|r| r.joint.as_deref()).collect();
        assert_eq!(joints, [None, Some("Dowels: Bottom / Left"), Some("Screws")]);
        assert_eq!(rules[0].text, "Nailer, cleat = none");
        assert_eq!(parse("  ").unwrap(), []);
        for wrong in ["nailer", "= Dowels", "nailer =", " , = none"] {
            assert!(parse(wrong).unwrap_err().contains("is not a rule"), "{wrong}");
        }
    }

    #[test]
    fn a_name_is_held_in_any_case_and_a_star_stands_for_the_rest() {
        let is = |pattern: &str, board: &str| parse(&format!("{pattern} = none")).unwrap()[0].matches(board);
        assert!(is("nailer", "Top Nailer 2"));
        assert!(!is("nailer", "Nail rail"));
        assert!(is("*", "Shelf"));
        assert!(is("end*", "End left"));
        assert!(!is("end*", "Left end"));
        assert!(is("*end", "Left End"));
        assert!(is("l*end*2", "Left end 2"));
        assert!(!is("ab*ba", "aba"));
        assert!(is("étagère", "ÉTAGÈRE 1"));
    }

    #[test]
    fn the_first_rule_of_either_board_wins() {
        let rules = parse("nailer = none; end = Dowels; shelf = Screws").unwrap();
        assert_eq!(first(&rules, "Shelf", "Finished end"), Some(1));
        assert_eq!(first(&rules, "Nailer", "Finished end"), Some(0));
        assert_eq!(first(&rules, "Shelf", "Left"), Some(2));
        assert_eq!(first(&rules, "Bottom", "Left"), None);
    }
}
