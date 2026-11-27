use crate::comments::FormatMarkdownLeadingComments;
use crate::prelude::*;
use biome_formatter::write;
use biome_markdown_syntax::{MdHtmlBlock, MdHtmlContent, MdHtmlContentFields, MdRoot};
use biome_rowan::AstNode;

#[derive(Debug, Clone, Default)]
pub(crate) struct FormatMdHtmlContent;
impl FormatNodeRule<MdHtmlContent> for FormatMdHtmlContent {
    fn fmt_fields(&self, node: &MdHtmlContent, f: &mut MarkdownFormatter) -> FormatResult<()> {
        let MdHtmlContentFields { value_token } = node.as_fields();
        let value_token = value_token?;

        let range = value_token.text_range();
        if is_embedded(node, f) {
            // The embedded code is the whole literal, leading comments
            // included, so the comments go inside the embedded element: the
            // HTML replacement prints them once, and without a replacement the
            // element still prints them. Printing them outside as well doubled
            // them on every format.
            let comments = f.context().comments().clone();
            let leading = FormatMarkdownLeadingComments(comments.leading_comments(node.syntax()));
            let content = format_with(|f| write!(f, [leading, value_token.format()]));
            let embedded = FormatEmbedded::new(range, &content, f)?;
            write!(f, [embedded])
        } else {
            write!(f, [value_token.format()])
        }
    }

    fn fmt_leading_comments(
        &self,
        node: &MdHtmlContent,
        f: &mut MarkdownFormatter,
    ) -> FormatResult<()> {
        if is_embedded(node, f) {
            // Formatted with the embedded code in `fmt_fields`.
            return Ok(());
        }
        let comments = f.context().comments().clone();
        FormatMarkdownLeadingComments(comments.leading_comments(node.syntax())).fmt(f)
    }
}

/// Returns `true` when the formatter of HTML formats the literal of `content`.
fn is_embedded(content: &MdHtmlContent, f: &MarkdownFormatter) -> bool {
    content.value_token().is_ok_and(|token| {
        f.context().is_embedded_node_range(token.text_range())
            && is_unindented_document_block(content)
    })
}

/// Returns `true` when the HTML block holding `content` starts at the first
/// column of the document, outside of lists and quotes.
///
/// The lines of other HTML blocks carry the indentation of their block, which
/// the formatted HTML would lose after its first line.
fn is_unindented_document_block(content: &MdHtmlContent) -> bool {
    let Some(block) = content.parent::<MdHtmlBlock>() else {
        return false;
    };
    block.indent().is_empty()
        && block
            .syntax()
            .grand_parent()
            .is_some_and(|node| MdRoot::can_cast(node.kind()))
}
