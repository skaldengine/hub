use pulldown_cmark::{Event, Options, Parser, Tag, TagEnd};

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Piece {
    pub text: String,
    pub bold: bool,
    pub code: bool,
    pub link: Option<String>,
}

pub type Line = Vec<Piece>;

#[derive(Clone, Debug, PartialEq)]
pub enum Block {
    Title(u8, Line),
    Text(Line),
    Item { deep: usize, mark: Option<u64>, line: Line },
    Quote(Line),
    Code(String),
    Table(Vec<Vec<Line>>),
    Rule,
}

#[derive(Default)]
struct Reader {
    all: Vec<Block>,
    line: Line,
    now: Piece,
    lists: Vec<Option<u64>>,
    fresh: bool,
    quotes: usize,
    title: u8,
    code: Option<String>,
    table: Option<Vec<Vec<Line>>>,
}

pub fn read(text: &str) -> Vec<Block> {
    let mut r = Reader::default();
    for event in Parser::new_ext(text, Options::ENABLE_TABLES | Options::ENABLE_STRIKETHROUGH) {
        r.take(event);
    }
    r.end();
    r.all
}

impl Reader {
    fn take(&mut self, event: Event) {
        match event {
            Event::Start(tag) => self.open(tag),
            Event::End(tag) => self.close(tag),
            Event::Text(t) => self.say(&t),
            Event::Code(t) => {
                self.now.code = true;
                self.say(&t);
                self.now.code = false;
            }
            Event::SoftBreak => self.say(" "),
            Event::HardBreak => self.say("\n"),
            Event::Rule => {
                self.end();
                self.all.push(Block::Rule);
            }
            _ => {}
        }
    }
    fn open(&mut self, tag: Tag) {
        match tag {
            Tag::Heading { level, .. } => {
                self.end();
                self.title = level as u8;
            }
            Tag::Paragraph => self.end(),
            Tag::BlockQuote(_) => {
                self.end();
                self.quotes += 1;
            }
            Tag::CodeBlock(_) => {
                self.end();
                self.code = Some(String::new());
            }
            Tag::List(first) => {
                self.end();
                self.lists.push(first);
            }
            Tag::Item => {
                self.end();
                self.fresh = true;
            }
            Tag::Table(_) => {
                self.end();
                self.table = Some(vec![]);
            }
            Tag::TableHead | Tag::TableRow => {
                if let Some(t) = &mut self.table {
                    t.push(vec![]);
                }
            }
            Tag::Strong => self.now.bold = true,
            Tag::Link { dest_url, .. } if dest_url.starts_with("https://") => self.now.link = Some(dest_url.into()),
            _ => {}
        }
    }
    fn close(&mut self, tag: TagEnd) {
        match tag {
            TagEnd::Strong => self.now.bold = false,
            TagEnd::Link => self.now.link = None,
            TagEnd::BlockQuote(_) => {
                self.end();
                self.quotes = self.quotes.saturating_sub(1);
            }
            TagEnd::CodeBlock => {
                let code = self.code.take().unwrap_or_default();
                self.all.push(Block::Code(code.trim_end().into()));
            }
            TagEnd::List(_) => {
                self.end();
                self.lists.pop();
            }
            TagEnd::TableCell => {
                let cell = std::mem::take(&mut self.line);
                if let Some(row) = self.table.as_mut().and_then(|t| t.last_mut()) {
                    row.push(cell);
                }
            }
            TagEnd::Table => {
                let rows = self.table.take().unwrap_or_default();
                self.all.push(Block::Table(rows.into_iter().filter(|r| r.iter().any(|c| !c.is_empty())).collect()));
            }
            TagEnd::Heading(_) => {
                self.end();
                self.title = 0;
            }
            TagEnd::Paragraph | TagEnd::Item => self.end(),
            _ => {}
        }
    }
    fn say(&mut self, words: &str) {
        if let Some(code) = &mut self.code {
            code.push_str(words);
            return;
        }
        let new = Piece { text: words.into(), ..self.now.clone() };
        match self.line.last_mut() {
            Some(p) if (p.bold, p.code, &p.link) == (new.bold, new.code, &new.link) => p.text.push_str(words),
            _ => self.line.push(new),
        }
    }
    fn end(&mut self) {
        let line = std::mem::take(&mut self.line);
        if line.iter().all(|p| p.text.trim().is_empty()) {
            return;
        }
        let deep = self.lists.len();
        let block = match self.lists.last_mut() {
            _ if self.title > 0 => Block::Title(self.title, line),
            Some(count) if std::mem::take(&mut self.fresh) => {
                let mark = *count;
                *count = mark.map(|n| n + 1);
                Block::Item { deep, mark, line }
            }
            Some(_) => Block::Item { deep: deep + 1, mark: Some(0), line },
            None if self.quotes > 0 => Block::Quote(line),
            None => Block::Text(line),
        };
        self.all.push(block);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn plain(line: &Line) -> String {
        line.iter().map(|p| p.text.as_str()).collect()
    }

    #[test]
    fn notes_become_blocks() {
        let text = "Hello\nworld.\n\n> **Early** alpha.\n\n## New\n\n- **One**: `skald new`, [docs](https://a.b/c)\n\
                    - Two\n  - Deep\n\n    more\n\n3. Three\n4. Four\n\n```sh\na\nb\n```\n\n| A | |\n|---|---|\n\
                    | `x` | long |\n\n---\n<b>html</b> [bad](file:///c)\n";
        let all = read(text);
        assert!(matches!(&all[0], Block::Text(l) if plain(l) == "Hello world."));
        assert!(matches!(&all[1], Block::Quote(l) if l[0].bold && l[0].text == "Early" && !l[1].bold));
        assert!(matches!(&all[2], Block::Title(2, l) if plain(l) == "New"));
        let Block::Item { deep: 1, mark: None, line } = &all[3] else { panic!("{:?}", all[3]) };
        assert_eq!(plain(line), "One: skald new, docs");
        assert!(line[2].code && line.last().unwrap().link.as_deref() == Some("https://a.b/c"));
        assert!(matches!(&all[5], Block::Item { deep: 2, mark: None, line } if plain(line) == "Deep"));
        assert!(matches!(&all[6], Block::Item { deep: 3, mark: Some(0), .. }));
        assert!(matches!(&all[7], Block::Item { mark: Some(3), .. }));
        assert!(matches!(&all[8], Block::Item { mark: Some(4), .. }));
        assert_eq!(all[9], Block::Code("a\nb".into()));
        assert!(matches!(&all[10], Block::Table(rows) if rows.len() == 2 && rows[1].len() == 2));
        assert_eq!(all[11], Block::Rule);
        assert!(matches!(&all[12], Block::Text(l) if plain(l) == "html bad" && l.iter().all(|p| p.link.is_none())));
        assert_eq!(all.len(), 13);
    }
}
