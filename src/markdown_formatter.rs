use std::fs;
use std::path::Path;

#[allow(dead_code)]
pub struct MarkdownFormatter {
    content: String,
}

#[allow(dead_code)]
impl MarkdownFormatter {
    pub fn new() -> Self {
        MarkdownFormatter {
            content: String::new(),
        }
    }

    pub fn title(&mut self, text: &str) {
        self.content.push_str(&format!("# {}\n\n", text));
    }

    pub fn heading2(&mut self, text: &str) {
        self.content.push_str(&format!("## {}\n\n", text));
    }

    pub fn heading3(&mut self, text: &str) {
        self.content.push_str(&format!("### {}\n\n", text));
    }

    pub fn section(&mut self, tag: &str, name: &str) {
        self.content.push_str(&format!("## {} - {}\n\n", tag, name));
    }

    pub fn subsection(&mut self, text: &str) {
        self.content.push_str(&format!("### {}\n\n", text));
    }

    pub fn line(&mut self, text: &str) {
        self.content.push_str(&format!("{}\n", text));
    }

    pub fn text(&mut self, text: &str) {
        self.content.push_str(&format!("{}\n", text));
    }

    pub fn code_block(&mut self, text: &str) {
        self.content.push_str("```\n");
        self.content.push_str(text);
        if !text.ends_with('\n') {
            self.content.push('\n');
        }
        self.content.push_str("```\n\n");
    }

    pub fn table(&mut self, headers: Vec<&str>, rows: Vec<Vec<String>>) {
        // Header
        self.content.push('|');
        for header in &headers {
            self.content.push_str(&format!(" {} |", header));
        }
        self.content.push('\n');

        // Separator
        self.content.push('|');
        for _ in &headers {
            self.content.push_str(" --- |");
        }
        self.content.push('\n');

        // Rows
        for row in rows {
            self.content.push('|');
            for cell in &row {
                self.content.push_str(&format!(" {} |", cell));
            }
            self.content.push('\n');
        }
        self.content.push('\n');
    }

    pub fn blank_line(&mut self) {
        self.content.push('\n');
    }

    pub fn get_content(&self) -> &str {
        &self.content
    }

    pub fn save_to_file(&self, path: &Path) -> std::io::Result<()> {
        fs::write(path, &self.content)?;
        Ok(())
    }

    pub fn print(&self) {
        println!("{}", self.content);
    }
}
