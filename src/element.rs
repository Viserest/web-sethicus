#[derive(Debug, Clone)]
pub enum Node {
    Text(String),
    Element(Element),
}

impl From<&str> for Node {
    fn from(s: &str) -> Self {
        Node::Text(s.to_owned())
    }
}

impl From<String> for Node {
    fn from(s: String) -> Self {
        Node::Text(s)
    }
}

impl From<Element> for Node {
    fn from(el: Element) -> Self {
        Node::Element(el)
    }
}

impl From<Vec<Node>> for Node {
    fn from(value: Vec<Node>) -> Self {
        Node::Element(Element::new("div").children(value))
    }
}
impl From<Vec<Element>> for Node {
    fn from(value: Vec<Element>) -> Self {
        Node::Element(Element::new("div").children(value))
    }
}

#[derive(Debug, Clone)]
pub struct Element {
    pub tag: String,
    pub attrs: Vec<(String, String)>,
    pub children: Vec<Node>,
}

impl Element {
    pub fn new(tag: impl Into<String>) -> Self {
        Self {
            tag: tag.into(),
            attrs: Vec::new(),
            children: Vec::new(),
        }
    }

    pub fn attr(mut self, key: impl Into<String>, value: impl Into<String>) -> Self {
        self.attrs.push((key.into(), value.into()));
        self
    }

    pub fn attrs<I, K, V>(mut self, attrs: I) -> Self
    where
        I: IntoIterator<Item = (K, V)>,
        K: Into<String>,
        V: Into<String>,
    {
        self.attrs
            .extend(attrs.into_iter().map(|(k, v)| (k.into(), v.into())));
        self
    }

    pub fn child(mut self, node: impl Into<Node>) -> Self {
        self.children.push(node.into());
        self
    }

    pub fn children<I, N>(mut self, children: I) -> Self
    where
        I: IntoIterator<Item = N>,
        N: Into<Node>,
    {
        self.children.extend(children.into_iter().map(Into::into));
        self
    }

    /// Writes this element and its children into the provided `String`.
    pub fn to_html(&self, sink: &mut String) {
        sink.push_str("<");
        sink.push_str(&self.tag);

        for (k, v) in &self.attrs {
            sink.push_str(" ");
            sink.push_str(k);
            sink.push_str("=\"");
            write_escaped(sink, v);
            sink.push_str("\"");
        }

        if is_void_element(&self.tag) && self.children.is_empty() {
            sink.push_str(" />");
            return;
        }

        sink.push_str(">");

        for child in &self.children {
            match child {
                Node::Text(text) => write_escaped(sink, text),
                Node::Element(el) => el.to_html(sink),
            }
        }

        sink.push_str("</");
        sink.push_str(&self.tag);
        sink.push_str(">");
    }
}

fn is_void_element(tag: &str) -> bool {
    matches!(
        tag.to_ascii_lowercase().as_str(),
        "area"
            | "base"
            | "br"
            | "col"
            | "embed"
            | "hr"
            | "img"
            | "input"
            | "link"
            | "meta"
            | "param"
            | "source"
            | "track"
            | "wbr"
    )
}

fn write_escaped(out: &mut String, input: &str) {
    for ch in input.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            _ => out.push(ch),
        }
    }
}

#[macro_export]
macro_rules! tag {
    // 1. Tag only -> delegates to full form
    ($name:expr) => {
        crate::element::Element::new($name)
    };

    // 2. Tag + attributes only -> delegates to full form
    ($name:expr, { $($k:tt : $v:expr),* $(,)? }) => {
        crate::element::Element::new($name)
            .attrs([$(($k, $v)),*])
    };

    // 3. Tag + children only -> delegates to full form
    ($name:expr, [ $($child:expr),* $(,)? ]) => {
        crate::element::Element::new($name)
            .children::<[_; _], crate::element::Node>([ $(crate::element::Node::from($child)),* ])
    };

    // 4. Canonical full form: tag!("el", { "key": value }, [ children... ])
    ($name:expr, { $($k:tt : $v:expr),* $(,)? }, [ $($child:expr),* $(,)? ]) => {
        crate::element::Element::new($name)
            .attrs([$(($k, $v)),*])
            .children::<[_; _], crate::element::Node>([ $(crate::element::Node::from($child)),* ])
    };
}
