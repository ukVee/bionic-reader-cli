use crate::config::Config;
use crate::parser::ParseState;
use crate::transform::acronym::AcronymDetector;
use crate::transform::bold::transform_text_with_acronyms;
use pulldown_cmark::{CodeBlockKind, Event, HeadingLevel, Options, Parser, Tag, TagEnd};

use super::scripts::JS;
use super::styles::CSS;

/// Encode spaces in a URL as %20.
fn encode_url_spaces(url: &str) -> String {
    url.replace(' ', "%20")
}

/// RSVP trigger button SVG icon.
const RSVP_ICON: &str = r#"<svg viewBox="0 0 24 24" fill="currentColor"><path d="M8 5v14l11-7z"/></svg>"#;

/// Counter for generating unique paragraph IDs.
struct ParagraphIdGenerator {
    counter: usize,
}

impl ParagraphIdGenerator {
    fn new() -> Self {
        Self { counter: 0 }
    }

    fn next(&mut self) -> String {
        self.counter += 1;
        format!("p-{}", self.counter)
    }
}

/// Render a markdown document to a self-contained HTML file.
#[must_use]
pub fn render_document(markdown: &str, title: &str, config: &Config) -> String {
    let content = render_content(markdown, config);

    format!(
        r#"<!DOCTYPE html>
<html lang="en">
<head>
  <meta charset="UTF-8">
  <meta name="viewport" content="width=device-width, initial-scale=1.0">
  <title>{title}</title>
  <style>
{css}
  </style>
</head>
<body>
  <article class="bionic-content">
{content}
  </article>

  <div id="rsvp-modal" class="rsvp-modal hidden" role="dialog" aria-modal="true" aria-labelledby="rsvp-title">
    <div class="rsvp-container">
      <h2 id="rsvp-title" class="visually-hidden">RSVP Speed Reader</h2>
      <div class="rsvp-display" role="region" aria-label="Word display">
        <span class="rsvp-prev" aria-hidden="true"></span>
        <span class="rsvp-current" aria-live="polite" aria-atomic="true"></span>
        <span class="rsvp-next" aria-hidden="true"></span>
      </div>
      <div class="rsvp-progress-bar" role="progressbar" aria-valuemin="0" aria-valuemax="100" aria-valuenow="0">
        <div class="rsvp-progress-fill"></div>
      </div>
      <div class="rsvp-controls" role="toolbar" aria-label="Playback controls">
        <button class="rsvp-btn" data-action="reset" aria-label="Reset to beginning" title="Reset (R)">↺</button>
        <button class="rsvp-btn" data-action="play" aria-label="Play" title="Play/Pause (Space)">▶</button>
        <select class="rsvp-speed" aria-label="Reading speed" title="Speed (↑/↓)">
          <option value="200"{wpm_200}>200 WPM</option>
          <option value="300"{wpm_300}>300 WPM</option>
          <option value="400"{wpm_400}>400 WPM</option>
          <option value="500"{wpm_500}>500 WPM</option>
          <option value="600"{wpm_600}>600 WPM</option>
          <option value="700"{wpm_700}>700 WPM</option>
          <option value="800"{wpm_800}>800 WPM</option>
        </select>
        <button class="rsvp-btn" data-action="close" aria-label="Close reader" title="Close (Esc)">✕</button>
      </div>
      <div class="rsvp-progress" aria-live="off"></div>
      <div class="rsvp-hints" aria-hidden="true">
        <kbd>Space</kbd> play/pause · <kbd>R</kbd> reset · <kbd>←</kbd><kbd>→</kbd> step · <kbd>↑</kbd><kbd>↓</kbd> speed · <kbd>Esc</kbd> close
      </div>
    </div>
  </div>
  <style>.visually-hidden{{position:absolute;width:1px;height:1px;padding:0;margin:-1px;overflow:hidden;clip:rect(0,0,0,0);border:0;}}</style>

  <script>
{js}
  </script>
</body>
</html>"#,
        title = html_escape::encode_text(title),
        css = CSS,
        content = content,
        js = JS,
        wpm_200 = if config.wpm == 200 { " selected" } else { "" },
        wpm_300 = if config.wpm == 300 { " selected" } else { "" },
        wpm_400 = if config.wpm == 400 { " selected" } else { "" },
        wpm_500 = if config.wpm == 500 { " selected" } else { "" },
        wpm_600 = if config.wpm == 600 { " selected" } else { "" },
        wpm_700 = if config.wpm == 700 { " selected" } else { "" },
        wpm_800 = if config.wpm == 800 { " selected" } else { "" },
    )
}

/// Render markdown content to HTML body content.
fn render_content(markdown: &str, config: &Config) -> String {
    let mut options = Options::empty();
    options.insert(Options::ENABLE_TABLES);
    let parser = Parser::new_ext(markdown, options);
    let mut state = ParseState::default();
    let mut output = String::with_capacity(markdown.len() * 2);
    let mut id_gen = ParagraphIdGenerator::new();
    let acronym_detector = AcronymDetector::new();

    // Track if we're at the start of a paragraph (for RSVP button injection)
    let mut at_paragraph_start = false;
    let mut current_paragraph_id = String::new();

    for event in parser {
        state.update(&event);

        match event {
            Event::Start(tag) => {
                output.push_str(&render_start_tag(&tag, &mut id_gen, &mut at_paragraph_start, &mut current_paragraph_id));
            }
            Event::End(tag_end) => {
                output.push_str(&render_end_tag(&tag_end));
                if matches!(tag_end, TagEnd::Paragraph) {
                    at_paragraph_start = false;
                }
            }
            Event::Text(text) => {
                if state.in_image {
                    // Inside <img alt="..."> - attribute-escape, no transforms
                    output.push_str(&html_escape::encode_double_quoted_attribute(&text));
                } else if state.should_skip_transform() {
                    // In code context - just escape HTML
                    output.push_str(&html_escape::encode_text(&text));
                } else {
                    // Inject RSVP button at start of paragraph
                    if at_paragraph_start {
                        output.push_str(&render_rsvp_button(&current_paragraph_id));
                        at_paragraph_start = false;
                    }

                    // Apply bionic transformations (bolding + acronym styling)
                    let transformed = transform_text_with_acronyms(&text, config.bold_ratio, &acronym_detector);
                    output.push_str(&transformed);
                }
            }
            Event::Code(code) => {
                output.push_str("<code>");
                output.push_str(&html_escape::encode_text(&code));
                output.push_str("</code>");
            }
            Event::Html(html) => {
                // Pass through raw HTML
                output.push_str(&html);
            }
            Event::InlineHtml(html) => {
                output.push_str(&html);
            }
            Event::SoftBreak => {
                output.push('\n');
            }
            Event::HardBreak => {
                output.push_str("<br>\n");
            }
            Event::Rule => {
                output.push_str("<hr>\n");
            }
            Event::FootnoteReference(name) => {
                let escaped_name = html_escape::encode_text(&name);
                output.push_str("<sup class=\"footnote-ref\"><a href=\"#fn-");
                output.push_str(&escaped_name);
                output.push_str("\">[");
                output.push_str(&escaped_name);
                output.push_str("]</a></sup>");
            }
            Event::TaskListMarker(checked) => {
                let check = if checked { "checked" } else { "" };
                output.push_str(&format!(r#"<input type="checkbox" disabled {check}> "#));
            }
        }
    }

    output
}

/// Render an opening tag.
fn render_start_tag(
    tag: &Tag,
    id_gen: &mut ParagraphIdGenerator,
    at_paragraph_start: &mut bool,
    current_paragraph_id: &mut String,
) -> String {
    match tag {
        Tag::Paragraph => {
            let id = id_gen.next();
            *at_paragraph_start = true;
            *current_paragraph_id = id.clone();
            format!(r#"<p data-paragraph-id="{id}">"#)
        }
        Tag::Heading { level, .. } => {
            let tag = heading_tag(*level);
            format!("<{tag}>")
        }
        Tag::BlockQuote => "<blockquote>\n".to_string(),
        Tag::CodeBlock(kind) => {
            match kind {
                CodeBlockKind::Fenced(lang) if !lang.is_empty() => {
                    format!(r#"<pre><code class="language-{}">"#, html_escape::encode_text(lang))
                }
                _ => "<pre><code>".to_string(),
            }
        }
        Tag::List(Some(start)) => format!(r#"<ol start="{start}">"#) + "\n",
        Tag::List(None) => "<ul>\n".to_string(),
        Tag::Item => "<li>".to_string(),
        Tag::FootnoteDefinition(name) => {
            format!(r#"<div class="footnote" id="fn-{name}">"#, name = html_escape::encode_text(name))
        }
        Tag::Table(_) => "<table>\n".to_string(),
        Tag::TableHead => "<thead>\n<tr>\n".to_string(),
        Tag::TableRow => "<tr>\n".to_string(),
        Tag::TableCell => "<td>".to_string(),
        Tag::Emphasis => "<em>".to_string(),
        Tag::Strong => "<strong>".to_string(),
        Tag::Strikethrough => "<del>".to_string(),
        Tag::Link { dest_url, title, .. } => {
            let title_attr = if title.is_empty() {
                String::new()
            } else {
                format!(r#" title="{}""#, html_escape::encode_double_quoted_attribute(title))
            };
            format!(
                r#"<a href="{}"{title_attr}>"#,
                html_escape::encode_double_quoted_attribute(&encode_url_spaces(dest_url))
            )
        }
        Tag::Image { dest_url, title, .. } => {
            let title_attr = if title.is_empty() {
                String::new()
            } else {
                format!(r#" title="{}""#, html_escape::encode_double_quoted_attribute(title))
            };
            format!(
                r#"<img src="{}" alt=""#,
                html_escape::encode_double_quoted_attribute(&encode_url_spaces(dest_url))
            ) + &title_attr
        }
        Tag::HtmlBlock => String::new(),
        Tag::MetadataBlock(_) => String::new(),
    }
}

/// Render a closing tag.
fn render_end_tag(tag_end: &TagEnd) -> String {
    match tag_end {
        TagEnd::Paragraph => "</p>\n".to_string(),
        TagEnd::Heading(level) => format!("</{}>\n", heading_tag(*level)),
        TagEnd::BlockQuote => "</blockquote>\n".to_string(),
        TagEnd::CodeBlock => "</code></pre>\n".to_string(),
        TagEnd::List(true) => "</ol>\n".to_string(),
        TagEnd::List(false) => "</ul>\n".to_string(),
        TagEnd::Item => "</li>\n".to_string(),
        TagEnd::FootnoteDefinition => "</div>\n".to_string(),
        TagEnd::Table => "</tbody>\n</table>\n".to_string(),
        TagEnd::TableHead => "</tr>\n</thead>\n<tbody>\n".to_string(),
        TagEnd::TableRow => "</tr>\n".to_string(),
        TagEnd::TableCell => "</td>\n".to_string(),
        TagEnd::Emphasis => "</em>".to_string(),
        TagEnd::Strong => "</strong>".to_string(),
        TagEnd::Strikethrough => "</del>".to_string(),
        TagEnd::Link => "</a>".to_string(),
        TagEnd::Image => r#"" />"#.to_string(),
        TagEnd::HtmlBlock => String::new(),
        TagEnd::MetadataBlock(_) => String::new(),
    }
}

/// Convert heading level to HTML tag name.
fn heading_tag(level: HeadingLevel) -> &'static str {
    match level {
        HeadingLevel::H1 => "h1",
        HeadingLevel::H2 => "h2",
        HeadingLevel::H3 => "h3",
        HeadingLevel::H4 => "h4",
        HeadingLevel::H5 => "h5",
        HeadingLevel::H6 => "h6",
    }
}

/// Render the RSVP trigger button.
fn render_rsvp_button(paragraph_id: &str) -> String {
    format!(
        r#"<span class="rsvp-trigger" data-paragraph-id="{id}" role="button" tabindex="0" aria-label="Open RSVP reader for this paragraph">{icon}</span>"#,
        id = html_escape::encode_double_quoted_attribute(paragraph_id),
        icon = RSVP_ICON
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn default_config() -> Config {
        Config::default()
    }

    #[test]
    fn test_render_simple_paragraph() {
        let config = default_config();
        let html = render_document("Hello world", "Test", &config);

        assert!(html.contains("<!DOCTYPE html>"));
        assert!(html.contains("<title>Test</title>"));
        assert!(html.contains("bionic-bold"));
        assert!(html.contains("rsvp-trigger"));
    }

    #[test]
    fn test_render_heading() {
        let config = default_config();
        let html = render_document("# Heading\n\nParagraph", "Test", &config);

        assert!(html.contains("<h1>"));
        assert!(html.contains("</h1>"));
    }

    #[test]
    fn test_render_code_block_not_transformed() {
        let config = default_config();
        let html = render_document("```\nHello world\n```", "Test", &config);

        assert!(html.contains("<pre><code>"));
        // Code should NOT have bionic-bold
        assert!(!html.contains("<pre><code><b class=\"bionic-bold\">"));
    }

    #[test]
    fn test_render_inline_code_not_transformed() {
        let config = default_config();
        let html = render_document("Use `hello world` command", "Test", &config);

        // The inline code content should not be transformed
        assert!(html.contains("<code>hello world</code>"));
    }

    #[test]
    fn test_render_acronym() {
        let config = default_config();
        let html = render_document("The API is great.", "Test", &config);

        assert!(html.contains("bionic-acronym"));
        assert!(html.contains(">API</span>"));
    }

    #[test]
    fn test_render_link() {
        let config = default_config();
        let html = render_document("[Click here](https://example.com)", "Test", &config);

        assert!(html.contains(r#"<a href="https://example.com">"#));
    }

    #[test]
    fn test_render_list() {
        let config = default_config();
        let html = render_document("- Item one\n- Item two", "Test", &config);

        assert!(html.contains("<ul>"));
        assert!(html.contains("<li>"));
    }

    #[test]
    fn test_paragraph_has_id() {
        let config = default_config();
        let html = render_document("First paragraph\n\nSecond paragraph", "Test", &config);

        assert!(html.contains(r#"data-paragraph-id="p-1""#));
        assert!(html.contains(r#"data-paragraph-id="p-2""#));
    }

    #[test]
    fn test_render_link_with_spaces_in_url() {
        let config = default_config();
        // pulldown-cmark requires angle brackets for URLs with spaces
        let html = render_document("[click](<my file.html>)", "Test", &config);
        assert!(html.contains(r#"href="my%20file.html""#));
    }

    #[test]
    fn test_render_image_with_spaces_in_url() {
        let config = default_config();
        let html = render_document("![alt](<my image.png>)", "Test", &config);
        assert!(html.contains(r#"src="my%20image.png""#));
    }

    #[test]
    fn test_wpm_selection_all_values() {
        for wpm in [200, 300, 400, 500, 600, 700, 800] {
            let config = Config {
                wpm,
                ..Config::default()
            };
            let html = render_document("Test", "Test", &config);
            let expected = format!(r#"<option value="{wpm}" selected>{wpm} WPM</option>"#);
            assert!(
                html.contains(&expected),
                "WPM {wpm} should have 'selected' attribute"
            );
        }
    }

    #[test]
    fn test_render_table_has_tbody_close() {
        let config = default_config();
        let html = render_document("| A | B |\n|---|---|\n| 1 | 2 |", "Test", &config);
        assert!(html.contains("<tbody>"), "Table should have <tbody>");
        assert!(html.contains("</tbody>"), "Table should have </tbody>");
        let tbody_close = html.find("</tbody>").unwrap();
        let table_close = html.find("</table>").unwrap();
        assert!(
            tbody_close < table_close,
            "</tbody> should come before </table>"
        );
    }

    #[test]
    fn test_render_image_alt_not_transformed() {
        let config = default_config();
        let html = render_document("![alt text](image.png)", "Test", &config);
        assert!(
            html.contains(r#"alt="alt text" />"#),
            "Image alt text should be plain, not bionic-transformed"
        );
        assert!(
            !html.contains(r#"alt="<b"#),
            "Image alt text should not contain HTML tags"
        );
    }

    #[test]
    fn test_rsvp_modal_present() {
        let config = default_config();
        let html = render_document("Test", "Test", &config);

        assert!(html.contains(r#"id="rsvp-modal""#));
        assert!(html.contains("rsvp-controls"));
        assert!(html.contains("rsvp-speed"));
    }
}
