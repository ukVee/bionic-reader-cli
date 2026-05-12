use pulldown_cmark::{Event, Tag, TagEnd};

/// State tracking during markdown parsing.
#[derive(Debug, Default)]
pub struct ParseState {
    /// Currently inside a code block (fenced or indented).
    pub in_code_block: bool,
    /// Depth of nested lists.
    pub list_depth: u32,
    /// Inside an HTML block.
    pub in_html_block: bool,
    /// Inside an image tag (alt text context).
    pub in_image: bool,
}

impl ParseState {
    /// Returns true if text should not be transformed (code context).
    pub fn should_skip_transform(&self) -> bool {
        self.in_code_block || self.in_html_block
    }

    /// Update state based on an event.
    pub fn update(&mut self, event: &Event) {
        match event {
            Event::Start(Tag::CodeBlock(_)) => self.in_code_block = true,
            Event::End(TagEnd::CodeBlock) => self.in_code_block = false,
            Event::Start(Tag::List(_)) => self.list_depth += 1,
            Event::End(TagEnd::List(_)) => self.list_depth = self.list_depth.saturating_sub(1),
            Event::Start(Tag::HtmlBlock) => self.in_html_block = true,
            Event::End(TagEnd::HtmlBlock) => self.in_html_block = false,
            Event::Start(Tag::Image { .. }) => self.in_image = true,
            Event::End(TagEnd::Image) => self.in_image = false,
            _ => {}
        }
    }

}

#[cfg(test)]
mod tests {
    use super::*;
    use pulldown_cmark::CodeBlockKind;

    #[test]
    fn test_initial_state() {
        let state = ParseState::default();
        assert!(!state.in_code_block);
        assert!(!state.should_skip_transform());
    }

    #[test]
    fn test_code_block_state() {
        let mut state = ParseState::default();

        state.update(&Event::Start(Tag::CodeBlock(CodeBlockKind::Fenced(
            "rust".into(),
        ))));
        assert!(state.in_code_block);
        assert!(state.should_skip_transform());

        state.update(&Event::End(TagEnd::CodeBlock));
        assert!(!state.in_code_block);
        assert!(!state.should_skip_transform());
    }

    #[test]
    fn test_list_depth() {
        let mut state = ParseState::default();

        state.update(&Event::Start(Tag::List(None)));
        assert_eq!(state.list_depth, 1);

        state.update(&Event::Start(Tag::List(Some(1))));
        assert_eq!(state.list_depth, 2);

        state.update(&Event::End(TagEnd::List(true)));
        assert_eq!(state.list_depth, 1);

        state.update(&Event::End(TagEnd::List(false)));
        assert_eq!(state.list_depth, 0);
    }

    #[test]
    fn test_image_state() {
        let mut state = ParseState::default();
        assert!(!state.in_image);

        state.update(&Event::Start(Tag::Image {
            link_type: pulldown_cmark::LinkType::Inline,
            dest_url: "img.png".into(),
            title: "".into(),
            id: "".into(),
        }));
        assert!(state.in_image);

        state.update(&Event::End(TagEnd::Image));
        assert!(!state.in_image);
    }
}
