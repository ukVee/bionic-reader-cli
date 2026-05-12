use regex::Regex;
use std::collections::HashSet;
use std::sync::OnceLock;

/// Common words that look like acronyms but aren't.
const FALSE_POSITIVES: &[&str] = &["I", "A", "OK", "AM", "PM", "US", "IT", "TV", "ID", "OR", "AN"];

/// Get the compiled regex for acronym matching.
/// Used by `detect` and `transform_acronyms`.
#[allow(dead_code)]
fn acronym_regex() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"\b[A-Z]{2,}\b").unwrap())
}

/// Detector for acronyms in text.
#[derive(Debug, Default)]
pub struct AcronymDetector {
    /// Known acronyms with their expansions (if available).
    expansions: std::collections::HashMap<String, Option<String>>,
}

impl AcronymDetector {
    /// Create a new acronym detector.
    pub fn new() -> Self {
        Self::default()
    }

    /// Detect acronyms in text using regex fallback.
    /// Used in Ollama integration phase.
    #[must_use]
    #[allow(dead_code)]
    pub fn detect(&self, text: &str) -> Vec<String> {
        let re = acronym_regex();
        let false_positives: HashSet<&str> = FALSE_POSITIVES.iter().copied().collect();

        re.find_iter(text)
            .map(|m| m.as_str().to_string())
            .filter(|s| !false_positives.contains(s.as_str()))
            .collect()
    }

    /// Check if a word is an acronym.
    #[must_use]
    pub fn is_acronym(&self, word: &str) -> bool {
        if word.len() < 2 {
            return false;
        }

        let false_positives: HashSet<&str> = FALSE_POSITIVES.iter().copied().collect();
        if false_positives.contains(word) {
            return false;
        }

        word.chars().all(|c| c.is_ascii_uppercase())
    }

    /// Get the expansion for an acronym, if known.
    #[must_use]
    pub fn get_expansion(&self, acronym: &str) -> Option<&str> {
        self.expansions
            .get(acronym)
            .and_then(|opt| opt.as_deref())
    }

    /// Add an expansion for an acronym.
    /// Used in Ollama integration phase.
    #[allow(dead_code)]
    pub fn add_expansion(&mut self, acronym: String, expansion: Option<String>) {
        self.expansions.insert(acronym, expansion);
    }
}

/// Style the acronym with CSS class and optional tooltip.
#[must_use]
pub fn style_acronym(acronym: &str, expansion: Option<&str>) -> String {
    match expansion {
        Some(exp) => {
            format!(
                r#"<span class="bionic-acronym" title="{}">{}</span>"#,
                html_escape::encode_double_quoted_attribute(exp),
                html_escape::encode_text(acronym)
            )
        }
        None => {
            format!(
                r#"<span class="bionic-acronym">{}</span>"#,
                html_escape::encode_text(acronym)
            )
        }
    }
}

/// Transform text by styling detected acronyms.
///
/// This function identifies acronyms and wraps them in styled spans.
/// Note: In production, use `transform_text_with_acronyms` instead.
#[must_use]
#[allow(dead_code)]
pub fn transform_acronyms(text: &str, detector: &AcronymDetector) -> String {
    let re = acronym_regex();
    let mut result = String::with_capacity(text.len() * 2);
    let mut last_end = 0;

    for mat in re.find_iter(text) {
        let acronym = mat.as_str();
        if !detector.is_acronym(acronym) {
            continue;
        }

        // Add text before this acronym
        result.push_str(&text[last_end..mat.start()]);

        // Add styled acronym
        let expansion = detector.get_expansion(acronym);
        result.push_str(&style_acronym(acronym, expansion));

        last_end = mat.end();
    }

    // Add remaining text
    result.push_str(&text[last_end..]);

    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_detect_acronyms() {
        let detector = AcronymDetector::new();
        let acronyms = detector.detect("The API and NASA work with HTTP.");

        assert!(acronyms.contains(&"API".to_string()));
        assert!(acronyms.contains(&"NASA".to_string()));
        assert!(acronyms.contains(&"HTTP".to_string()));
    }

    #[test]
    fn test_detect_filters_false_positives() {
        let detector = AcronymDetector::new();
        let acronyms = detector.detect("I AM OK with US IT TV.");

        // All of these are in FALSE_POSITIVES
        assert!(acronyms.is_empty());
    }

    #[test]
    fn test_is_acronym() {
        let detector = AcronymDetector::new();

        assert!(detector.is_acronym("API"));
        assert!(detector.is_acronym("NASA"));
        assert!(!detector.is_acronym("Api")); // Mixed case
        assert!(!detector.is_acronym("I")); // Single letter
        assert!(!detector.is_acronym("OK")); // False positive
    }

    #[test]
    fn test_style_acronym_without_expansion() {
        let result = style_acronym("API", None);
        assert_eq!(result, r#"<span class="bionic-acronym">API</span>"#);
    }

    #[test]
    fn test_style_acronym_with_expansion() {
        let result = style_acronym("API", Some("Application Programming Interface"));
        assert!(result.contains("title=\"Application Programming Interface\""));
        assert!(result.contains(">API</span>"));
    }

    #[test]
    fn test_style_acronym_escapes_html() {
        let result = style_acronym("XSS", Some("Cross-Site <script>Scripting</script>"));
        assert!(!result.contains("<script>"));
        assert!(result.contains("&lt;script&gt;"));
    }

    #[test]
    fn test_transform_acronyms() {
        let detector = AcronymDetector::new();
        let result = transform_acronyms("The API is great.", &detector);

        assert!(result.contains(r#"<span class="bionic-acronym">API</span>"#));
        assert!(result.starts_with("The "));
        assert!(result.ends_with(" is great."));
    }
}
