//! MarkdownView — a simple markdown renderer that converts markdown text to a
//! tree of styled widgets.

use crate::*;

/// Builder for a MarkdownView component.
pub struct MarkdownViewBuilder<M> {
    pub id: WidgetKey,
    pub text: String,
    _phantom: std::marker::PhantomData<M>,
}

/// Create a new MarkdownView builder with initial markdown text.
pub fn markdown_view<M: Clone + 'static>(
    id: impl Into<WidgetKey>,
    text: impl Into<String>,
) -> MarkdownViewBuilder<M> {
    MarkdownViewBuilder::<M> {
        id: id.into(),
        text: text.into(),
        _phantom: std::marker::PhantomData,
    }
}

impl<M: Clone + 'static> MarkdownViewBuilder<M> {
    /// Set the markdown source text.
    pub fn text(mut self, value: impl Into<String>) -> Self {
        self.text = value.into();
        self
    }
}

/// The text of a line's inline markdown with its markup removed
/// (ROADMAP 158): `**strong**`, `__strong__`, `*em*` and `_em_` keep their
/// text, `` `code` `` its content verbatim, `[text](url)` its text, and a
/// backslash escapes the next punctuation mark. A marker with no match
/// stays as typed, and `_` inside a word (`snake_case`) is not a marker.
///
/// Labels have one weight and style, so emphasis is not drawn: this keeps
/// the markers from being painted and read aloud.
fn inline_text(text: &str) -> String {
    let chars: Vec<char> = text.chars().collect();
    let mut out = String::with_capacity(text.len());
    let mut i = 0;
    let find = |from: usize, pattern: &[char]| -> Option<usize> {
        (from..=chars.len().saturating_sub(pattern.len()))
            .find(|&k| chars[k..k + pattern.len()] == *pattern)
    };
    let word = |k: Option<&char>| k.is_some_and(|c| c.is_alphanumeric());
    while i < chars.len() {
        let c = chars[i];
        match c {
            '\\' if chars.get(i + 1).is_some_and(|n| n.is_ascii_punctuation()) => {
                out.push(chars[i + 1]);
                i += 2;
                continue;
            }
            '`' => {
                if let Some(end) = find(i + 1, &['`']) {
                    out.extend(&chars[i + 1..end]);
                    i = end + 1;
                    continue;
                }
            }
            '[' => {
                if let Some(close) = find(i + 1, &[']', '('])
                    && let Some(end) = find(close + 2, &[')'])
                {
                    out.push_str(&inline_text(
                        &chars[i + 1..close].iter().collect::<String>(),
                    ));
                    i = end + 1;
                    continue;
                }
            }
            '*' | '_' => {
                let double = chars.get(i + 1) == Some(&c);
                let marker: &[char] = if double { &[c, c] } else { &[c] };
                let open = i + marker.len();
                // An opener is followed by text, and `_` must not sit
                // inside a word.
                let opens = chars.get(open).is_some_and(|n| !n.is_whitespace())
                    && !(c == '_' && word(i.checked_sub(1).and_then(|k| chars.get(k))));
                if opens
                    && let Some(close) =
                        (open + 1..=chars.len().saturating_sub(marker.len())).find(|&k| {
                            chars[k..k + marker.len()] == *marker
                                && !chars[k - 1].is_whitespace()
                                && !(c == '_' && word(chars.get(k + marker.len())))
                        })
                {
                    out.push_str(&inline_text(&chars[open..close].iter().collect::<String>()));
                    i = close + marker.len();
                    continue;
                }
            }
            _ => {}
        }
        out.push(c);
        i += 1;
    }
    out
}

/// Parse a single line of markdown and return zero or more widget nodes.
fn parse_line<M: Clone + 'static>(line: &str, nodes: &mut Vec<WidgetNode<M>>) {
    let trimmed = line.trim();

    if trimmed.is_empty() {
        // Spacer for empty lines
        nodes.push(column::<M>().height(8.0).build());
        return;
    }

    // Headings
    if trimmed.starts_with("### ") {
        let text = trimmed.trim_start_matches("### ");
        nodes.push(label_with_size::<M>(inline_text(text), 18.0));
        return;
    }
    if trimmed.starts_with("## ") {
        let text = trimmed.trim_start_matches("## ");
        nodes.push(label_with_size::<M>(inline_text(text), 22.0));
        return;
    }
    if trimmed.starts_with("# ") {
        let text = trimmed.trim_start_matches("# ");
        nodes.push(label_with_size::<M>(inline_text(text), 28.0));
        return;
    }

    // Unordered list: "- ", "* " or "+ " (ROADMAP 158 adds the last two).
    if let Some(text) = ["- ", "* ", "+ "]
        .iter()
        .find_map(|bullet| trimmed.strip_prefix(bullet))
    {
        // ROADMAP 158: a gap between the bullet and its text.
        nodes.push(
            row::<M>()
                .gap(6.0)
                .child(crate::label_builder::<M>("•").decorative().build())
                .child(label::<M>(inline_text(text)))
                .build(),
        );
        return;
    }

    // Blockquote
    if trimmed.starts_with("> ") {
        use crate::style::Styled;
        let text = trimmed.trim_start_matches("> ");
        // ROADMAP 183: a padded Muted panel with muted text, as callout's; an
        // unpadded outlined card put the text on its border.
        nodes.push(
            card::<M>()
                .variant(CardVariant::Muted)
                .padding(8.0)
                .child(
                    crate::label_builder::<M>(inline_text(text))
                        .text_color(crate::style::ColorToken::MutedForeground)
                        .build(),
                )
                .build(),
        );
        return;
    }

    // Regular body text (14px)
    nodes.push(label::<M>(inline_text(trimmed)));
}

impl<M: Clone + 'static> From<MarkdownViewBuilder<M>> for WidgetNode<M> {
    fn from(b: MarkdownViewBuilder<M>) -> Self {
        let mut col = column::<M>().key(b.id).gap(0.0);
        let mut nodes: Vec<WidgetNode<M>> = Vec::new();
        let mut in_code_block = false;
        let mut code_buffer: Vec<String> = Vec::new();

        for line in b.text.lines() {
            let trimmed = line.trim();

            // Toggle code block mode on ``` delimiters
            if trimmed.starts_with("```") {
                if in_code_block {
                    // End code block — emit buffered lines as a card
                    let code_text = code_buffer.join("\n");
                    nodes.push(
                        card::<M>()
                            .variant(CardVariant::Outlined)
                            .child(label::<M>(code_text))
                            .build(),
                    );
                    code_buffer.clear();
                }
                in_code_block = !in_code_block;
                continue;
            }

            if in_code_block {
                code_buffer.push(line.to_string());
                continue;
            }

            parse_line(line, &mut nodes);
        }

        // Flush any code block that was never closed
        if in_code_block && !code_buffer.is_empty() {
            let code_text = code_buffer.join("\n");
            nodes.push(
                card::<M>()
                    .variant(CardVariant::Outlined)
                    .child(label::<M>(code_text))
                    .build(),
            );
        }

        for node in nodes {
            col = col.child(node);
        }

        col.build()
    }
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------
#[cfg(test)]
mod tests {
    use super::*;
    use acmeui_core::NodeId;
    use acmeui_layout::LayoutKind;

    #[derive(Clone, Debug, PartialEq)]
    enum TestMsg {}

    #[test]
    fn markdown_view_has_non_zero_layout_rect() {
        let node: WidgetNode<TestMsg> =
            markdown_view("md", "# Hello\n\nThis is a paragraph.").into();
        let layout = node.to_layout(NodeId::new(1));
        assert_eq!(layout.style.kind, LayoutKind::Column);
        // h1 + spacer + paragraph = 3 children
        assert_eq!(layout.children.len(), 3);
    }

    #[test]
    fn markdown_view_builder_defaults() {
        let mv = markdown_view::<TestMsg>("md", "default text");
        assert_eq!(mv.text, "default text");
    }

    #[test]
    fn markdown_view_parses_headings() {
        let mv = markdown_view::<TestMsg>("md", "# H1\n## H2\n### H3");
        assert_eq!(mv.text, "# H1\n## H2\n### H3");
    }

    #[test]
    fn markdown_view_code_block() {
        let md = "before\n```\ncode block\n```\nafter";
        let node: WidgetNode<TestMsg> = markdown_view("md", md).into();
        let layout = node.to_layout(NodeId::new(1));
        // before + code card + after = 3 children
        assert_eq!(layout.children.len(), 3);
    }

    #[test]
    fn markdown_view_list_and_blockquote() {
        let md = "- item\n> quote";
        let node: WidgetNode<TestMsg> = markdown_view("md", md).into();
        let layout = node.to_layout(NodeId::new(1));
        // list row + blockquote card = 2 children
        assert_eq!(layout.children.len(), 2);
    }

    /// ROADMAP 158: inline markup is removed, its text kept.
    #[test]
    fn inline_markup_keeps_its_text_without_the_markers() {
        for (source, shown) in [
            ("Ships **today**.", "Ships today."),
            ("__strong__ and *em* and _em_", "strong and em and em"),
            ("Run `cargo *test*` now", "Run cargo *test* now"),
            (
                "See [the guide](https://example.com/a_b).",
                "See the guide.",
            ),
            ("[**Bold** link](u)", "Bold link"),
            ("snake_case_name stays", "snake_case_name stays"),
            // An opener inside a word, or a closer after a space, is text.
            ("snake_case and tail_", "snake_case and tail_"),
            ("*a *b", "*a *b"),
            ("2 * 3 * 4", "2 * 3 * 4"),
            ("an **unclosed marker", "an **unclosed marker"),
            ("\\*literal\\* and \\[x\\]", "*literal* and [x]"),
            ("中文 **粗體** 與 *斜體*", "中文 粗體 與 斜體"),
            ("`unclosed", "`unclosed"),
            ("[no link] here", "[no link] here"),
        ] {
            assert_eq!(inline_text(source), shown, "{source}");
        }
    }

    /// ROADMAP 158: every kind of line shows its inline text; code blocks
    /// stay verbatim, and "* " and "+ " are bullets too.
    #[test]
    fn every_line_kind_strips_inline_markup_but_code_blocks_stay_verbatim() {
        let md = "# **Notes**\nShips *today*.\n- one `a`\n* two\n+ [three](x)\n> **quoted**\n```\n**raw**\n```";
        let node: WidgetNode<TestMsg> = markdown_view("md", md).into();
        fn texts(node: &WidgetNode<TestMsg>, out: &mut Vec<String>) {
            if let WidgetNode::Label(l) = node
                && !l.decorative
            {
                out.push(l.text.clone());
            }
            for c in node.children() {
                texts(c, out);
            }
        }
        let mut out = Vec::new();
        texts(&node, &mut out);
        assert_eq!(
            out,
            [
                "Notes",
                "Ships today.",
                "one a",
                "two",
                "three",
                "quoted",
                "**raw**"
            ]
        );
        // Each bullet row keeps a gap between the bullet and its text.
        let gaps: Vec<_> = node
            .children()
            .iter()
            .filter_map(|c| match c {
                WidgetNode::Row(r) => Some(r.gap),
                _ => None,
            })
            .collect();
        assert_eq!(gaps, [6.0, 6.0, 6.0]);
    }

    /// ROADMAP 183: a blockquote is a padded Muted panel with muted text.
    #[test]
    fn a_blockquote_is_a_padded_muted_panel() {
        let node: WidgetNode<TestMsg> = markdown_view("md", "> Quoted").into();
        let WidgetNode::Card(quote) = &node.children()[0] else {
            panic!("expected the quote card");
        };
        assert_eq!(quote.variant, CardVariant::Muted);
        assert_eq!(quote.padding, acmeui_layout::Edges::all(8.0));
        let WidgetNode::Label(l) = &quote.children[0] else {
            panic!("expected the quote text");
        };
        assert_eq!(l.text, "Quoted");
        assert_eq!(
            l.style.text_color,
            Some(crate::style::ColorToken::MutedForeground)
        );
    }
}
