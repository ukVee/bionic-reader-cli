use crate::transform::acronym::{style_acronym, AcronymDetector};

/// Calculate the number of characters to bold based on word length and ratio.
fn calculate_bold_length(word_len: usize, ratio: f32) -> usize {
    if word_len == 0 {
        return 0;
    }
    let bold = (word_len as f32 * ratio).floor() as usize;
    bold.max(1).min(word_len)
}

/// Split a word into bold and non-bold parts based on the bionic reading ratio.
///
/// Returns a tuple of (bold_part, rest).
#[must_use]
pub fn boldify(word: &str, ratio: f32) -> (String, String) {
    let chars: Vec<char> = word.chars().collect();
    let bold_len = calculate_bold_length(chars.len(), ratio);
    let bold_part: String = chars[..bold_len].iter().collect();
    let rest: String = chars[bold_len..].iter().collect();
    (bold_part, rest)
}

/// Transform a single word with bionic bolding.
fn transform_word_bold(word: &str, ratio: f32) -> String {
    let (bold, rest) = boldify(word, ratio);
    format!("<b class=\"bionic-bold\">{}</b>{}", bold, rest)
}

/// Transform text by bolding the leading portion of each word.
///
/// This function identifies word boundaries and applies bionic bolding
/// while preserving whitespace and punctuation.
/// Note: In production, use `transform_text_with_acronyms` instead.
#[must_use]
#[allow(dead_code)]
pub fn transform_text(text: &str, ratio: f32) -> String {
    let mut result = String::with_capacity(text.len() * 2);
    let mut current_word = String::new();

    for ch in text.chars() {
        if ch.is_alphanumeric() || ch == '\'' || ch == '-' {
            // Part of a word (include apostrophes and hyphens)
            current_word.push(ch);
        } else {
            // End of word, flush it
            if !current_word.is_empty() {
                result.push_str(&transform_word_bold(&current_word, ratio));
                current_word.clear();
            }
            result.push(ch);
        }
    }

    // Flush any remaining word
    if !current_word.is_empty() {
        result.push_str(&transform_word_bold(&current_word, ratio));
    }

    result
}

/// Transform text with both bionic bolding and acronym styling.
///
/// This function handles both transformations together to avoid
/// corrupting HTML when applying them sequentially.
/// Acronyms are styled with purple color; other words get bionic bolding.
#[must_use]
pub fn transform_text_with_acronyms(
    text: &str,
    ratio: f32,
    detector: &AcronymDetector,
) -> String {
    let mut result = String::with_capacity(text.len() * 2);
    let mut current_word = String::new();

    for ch in text.chars() {
        if ch.is_alphanumeric() || ch == '\'' || ch == '-' {
            // Part of a word (include apostrophes and hyphens)
            current_word.push(ch);
        } else {
            // End of word, flush it
            if !current_word.is_empty() {
                if detector.is_acronym(&current_word) {
                    // Acronym: style with purple, no bionic bolding
                    let expansion = detector.get_expansion(&current_word);
                    result.push_str(&style_acronym(&current_word, expansion));
                } else {
                    // Regular word: apply bionic bolding
                    result.push_str(&transform_word_bold(&current_word, ratio));
                }
                current_word.clear();
            }
            result.push(ch);
        }
    }

    // Flush any remaining word
    if !current_word.is_empty() {
        if detector.is_acronym(&current_word) {
            let expansion = detector.get_expansion(&current_word);
            result.push_str(&style_acronym(&current_word, expansion));
        } else {
            result.push_str(&transform_word_bold(&current_word, ratio));
        }
    }

    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_calculate_bold_length() {
        // Empty word
        assert_eq!(calculate_bold_length(0, 0.4), 0);

        // Single character
        assert_eq!(calculate_bold_length(1, 0.4), 1);

        // Short words
        assert_eq!(calculate_bold_length(2, 0.4), 1);
        assert_eq!(calculate_bold_length(3, 0.4), 1);

        // Medium words
        assert_eq!(calculate_bold_length(5, 0.4), 2);
        assert_eq!(calculate_bold_length(7, 0.4), 2);
        assert_eq!(calculate_bold_length(10, 0.4), 4);

        // Different ratios
        assert_eq!(calculate_bold_length(10, 0.5), 5);
        assert_eq!(calculate_bold_length(10, 0.3), 3);
    }

    #[test]
    fn test_boldify() {
        assert_eq!(boldify("Hello", 0.4), ("He".to_string(), "llo".to_string()));
        assert_eq!(boldify("a", 0.4), ("a".to_string(), "".to_string()));
        assert_eq!(boldify("to", 0.4), ("t".to_string(), "o".to_string()));
        assert_eq!(
            boldify("programming", 0.4),
            ("prog".to_string(), "ramming".to_string())
        );
    }

    #[test]
    fn test_boldify_unicode() {
        // Unicode characters should work correctly
        assert_eq!(boldify("héllo", 0.4), ("hé".to_string(), "llo".to_string()));
        assert_eq!(boldify("日本語", 0.4), ("日".to_string(), "本語".to_string()));
    }

    #[test]
    fn test_transform_text_simple() {
        let result = transform_text("Hello world", 0.4);
        assert!(result.contains("<b class=\"bionic-bold\">He</b>llo"));
        assert!(result.contains("<b class=\"bionic-bold\">wo</b>rld"));
    }

    #[test]
    fn test_transform_text_preserves_whitespace() {
        let result = transform_text("Hello  world", 0.4);
        assert!(result.contains("llo  <b"));
    }

    #[test]
    fn test_transform_text_with_punctuation() {
        let result = transform_text("Hello, world!", 0.4);
        assert!(result.contains("llo, "));
        assert!(result.contains("rld!"));
    }

    #[test]
    fn test_transform_text_contractions() {
        let result = transform_text("don't", 0.4);
        // "don't" is 5 chars, bold 2
        assert!(result.contains("<b class=\"bionic-bold\">do</b>n't"));
    }
}
