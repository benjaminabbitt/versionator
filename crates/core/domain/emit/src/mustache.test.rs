use super::*;
use crate::{Error, Value};

fn context(pairs: &[(&str, &str)]) -> Context {
    let mut context = Context::new();
    for (name, value) in pairs {
        context.set(name, Value::Text((*value).to_string()));
    }
    context
}

fn render(source: &str, context: &Context) -> String {
    Template::parse(source)
        .unwrap()
        .render(context)
        .unwrap()
        .text
}

fn render_error(source: &str, context: &Context) -> Error {
    match Template::parse(source).and_then(|t| t.render(context)) {
        Err(error) => error,
        Ok(rendered) => panic!("rendered {:?}", rendered.text),
    }
}

#[test]
fn test_text_without_tags_is_itself() {
    assert_eq!(
        render("plain text\n  with lines\n", &Context::new()),
        "plain text\n  with lines\n"
    );
    assert_eq!(render("", &Context::new()), "");
    assert_eq!(
        render("a { b } c {x} {", &Context::new()),
        "a { b } c {x} {"
    );
}

#[test]
fn test_a_variable_is_replaced_by_its_text() {
    assert_eq!(
        render(
            "v{{major}}.{{minor}}",
            &context(&[("major", "1"), ("minor", "2")])
        ),
        "v1.2"
    );
}

#[test]
fn test_names_are_trimmed_inside_the_tag() {
    assert_eq!(
        render("{{ major }}|{{\tmajor  }}", &context(&[("major", "1")])),
        "1|1"
    );
}

#[test]
fn test_a_variable_is_rendered_raw_with_no_html_escaping() {
    let c = context(&[("v", "<a href=\"x\">'&'</a>")]);
    assert_eq!(render("{{v}}", &c), "<a href=\"x\">'&'</a>");
}

#[test]
fn test_triple_braces_and_ampersand_render_the_same_as_double() {
    let c = context(&[("v", "<&>")]);
    assert_eq!(render("{{{v}}}", &c), "<&>");
    assert_eq!(render("{{&v}}", &c), "<&>");
    assert_eq!(render("{{& v }}", &c), "<&>");
    assert_eq!(render("{{{ v }}}", &c), "<&>");
}

#[test]
fn test_an_unknown_variable_is_an_error_naming_it_and_its_line() {
    assert_eq!(
        render_error("a\nb {{nope}}", &Context::new()),
        Error::UnknownVariable {
            name: "nope".to_string(),
            line: 2
        }
    );
}

#[test]
fn test_an_empty_value_renders_empty_and_is_not_unknown() {
    assert_eq!(render("[{{v}}]", &context(&[("v", "")])), "[]");
}

#[test]
fn test_a_section_renders_when_the_value_is_true_or_non_empty() {
    let mut c = Context::new();
    c.set("yes", Value::Bool(true));
    c.set("no", Value::Bool(false));
    c.set("text", Value::Text("x".to_string()));
    c.set("empty", Value::Text(String::new()));
    assert_eq!(
        render(
            "{{#yes}}A{{/yes}}{{#no}}B{{/no}}{{#text}}C{{/text}}{{#empty}}D{{/empty}}",
            &c
        ),
        "AC"
    );
}

#[test]
fn test_an_inverted_section_renders_when_the_value_is_false_or_empty() {
    let mut c = Context::new();
    c.set("yes", Value::Bool(true));
    c.set("no", Value::Bool(false));
    c.set("empty", Value::Text(String::new()));
    assert_eq!(
        render("{{^yes}}A{{/yes}}{{^no}}B{{/no}}{{^empty}}C{{/empty}}", &c),
        "BC"
    );
}

#[test]
fn test_a_section_over_a_list_renders_once_per_item_with_the_item_in_scope() {
    let mut c = Context::new();
    c.set(
        "items",
        Value::List(vec![
            Value::Text("a".to_string()),
            Value::Text("b".to_string()),
            Value::Text("c".to_string()),
        ]),
    );
    assert_eq!(render("{{#items}}[{{.}}]{{/items}}", &c), "[a][b][c]");
    c.set("none", Value::List(vec![]));
    assert_eq!(
        render("{{#none}}x{{/none}}{{^none}}empty{{/none}}", &c),
        "empty"
    );
}

#[test]
fn test_a_section_over_a_map_puts_its_names_in_scope_over_the_outer_ones() {
    let mut inner = std::collections::BTreeMap::new();
    inner.insert("name".to_string(), Value::Text("inner".to_string()));
    let mut c = context(&[("name", "outer"), ("other", "o")]);
    c.set("scope", Value::Map(inner));
    assert_eq!(
        render("{{name}} {{#scope}}{{name}} {{other}}{{/scope}}", &c),
        "outer inner o"
    );
}

#[test]
fn test_dotted_names_descend_into_maps() {
    let mut commit = std::collections::BTreeMap::new();
    commit.insert("author".to_string(), Value::Text("Ada".to_string()));
    let mut c = Context::new();
    c.set("commit", Value::Map(commit));
    assert_eq!(render("{{commit.author}}", &c), "Ada");
    assert_eq!(
        render_error("{{commit.nobody}}", &c),
        Error::UnknownVariable {
            name: "commit.nobody".to_string(),
            line: 1
        }
    );
    assert_eq!(
        render_error("{{author.commit}}", &c),
        Error::UnknownVariable {
            name: "author.commit".to_string(),
            line: 1
        }
    );
}

#[test]
fn test_a_dotted_name_through_a_text_is_unknown() {
    assert_eq!(
        render_error("{{a.b}}", &context(&[("a", "x")])),
        Error::UnknownVariable {
            name: "a.b".to_string(),
            line: 1
        }
    );
}

#[test]
fn test_sections_nest() {
    let mut c = Context::new();
    c.set("a", Value::Bool(true));
    c.set("b", Value::Bool(false));
    assert_eq!(
        render("{{#a}}1{{#b}}2{{/b}}{{^b}}3{{/b}}4{{/a}}", &c),
        "134"
    );
}

#[test]
fn test_a_section_of_an_unknown_name_is_an_error() {
    assert_eq!(
        render_error("{{#nope}}x{{/nope}}", &Context::new()),
        Error::UnknownVariable {
            name: "nope".to_string(),
            line: 1
        }
    );
    assert_eq!(
        render_error("{{^nope}}x{{/nope}}", &Context::new()),
        Error::UnknownVariable {
            name: "nope".to_string(),
            line: 1
        }
    );
}

#[test]
fn test_a_section_that_does_not_render_does_not_check_its_inside() {
    let mut c = Context::new();
    c.set("off", Value::Bool(false));
    assert_eq!(render("{{#off}}{{unknown}}{{/off}}", &c), "");
}

#[test]
fn test_a_comment_renders_nothing() {
    assert_eq!(render("a{{! a comment }}b", &Context::new()), "ab");
    assert_eq!(render("a{{!\nmulti\nline\n}}b", &Context::new()), "ab");
}

#[test]
fn test_delimiters_can_be_changed() {
    let c = context(&[("v", "1")]);
    assert_eq!(render("{{=<% %>=}}<%v%> {{v}}", &c), "1 {{v}}");
    assert_eq!(render("{{=| |=}}|v| |={{ }}=|{{v}}", &c), "1 1");
}

#[test]
fn test_bad_delimiters_are_refused() {
    for source in ["{{=}}", "{{=a=}}", "{{=a b c=}}", "{{= =}}", "{{=a =b=}}"] {
        assert!(
            matches!(
                Template::parse(source),
                Err(Error::InvalidDelimiters { .. })
            ),
            "{source}"
        );
    }
}

#[test]
fn test_a_standalone_section_line_leaves_no_blank_line() {
    let mut c = Context::new();
    c.set("on", Value::Bool(true));
    c.set("off", Value::Bool(false));
    assert_eq!(render("a\n{{#on}}\nb\n{{/on}}\nc\n", &c), "a\nb\nc\n");
    assert_eq!(render("a\n  {{#off}}\nb\n  {{/off}}\nc\n", &c), "a\nc\n");
    assert_eq!(render("a\n{{^off}}\nb\n{{/off}}\nc", &c), "a\nb\nc");
}

#[test]
fn test_a_standalone_comment_and_delimiter_line_leave_no_blank_line() {
    assert_eq!(render("a\n  {{! note }}  \nb\n", &Context::new()), "a\nb\n");
    assert_eq!(render("a\n{{=| |=}}\nb\n", &Context::new()), "a\nb\n");
}

#[test]
fn test_a_tag_with_text_on_its_line_is_not_standalone() {
    let mut c = Context::new();
    c.set("on", Value::Bool(true));
    assert_eq!(render("a\n x {{#on}}\nb\n{{/on}}\n", &c), "a\n x \nb\n");
    assert_eq!(render("{{#on}}x{{/on}}\n", &c), "x\n");
    assert_eq!(render("{{#on}} \nb\n{{/on}} y\n", &c), "b\n y\n");
}

#[test]
fn test_a_variable_line_is_never_standalone() {
    assert_eq!(
        render("a\n  {{v}}  \nb", &context(&[("v", "x")])),
        "a\n  x  \nb"
    );
}

#[test]
fn test_carriage_returns_end_a_standalone_line_too() {
    let mut c = Context::new();
    c.set("on", Value::Bool(true));
    assert_eq!(
        render("a\r\n{{#on}}\r\nb\r\n{{/on}}\r\nc", &c),
        "a\r\nb\r\nc"
    );
}

#[test]
fn test_a_standalone_tag_at_the_very_end_needs_no_newline() {
    let mut c = Context::new();
    c.set("on", Value::Bool(true));
    assert_eq!(render("a\n{{#on}}\nb\n{{/on}}", &c), "a\nb\n");
}

#[test]
fn test_malformed_templates_are_refused_with_their_line() {
    assert_eq!(
        Template::parse("a\n{{x").unwrap_err(),
        Error::UnclosedTag { line: 2 }
    );
    assert_eq!(
        Template::parse("{{}}").unwrap_err(),
        Error::EmptyTag { line: 1 }
    );
    assert_eq!(
        Template::parse("{{  }}").unwrap_err(),
        Error::EmptyTag { line: 1 }
    );
    assert_eq!(
        Template::parse("{{#a}}x").unwrap_err(),
        Error::UnclosedSection {
            name: "a".to_string(),
            line: 1
        }
    );
    assert_eq!(
        Template::parse("x\n{{/a}}").unwrap_err(),
        Error::UnexpectedClose {
            name: "a".to_string(),
            line: 2
        }
    );
    assert_eq!(
        Template::parse("{{#a}}{{/b}}").unwrap_err(),
        Error::MismatchedClose {
            expected: "a".to_string(),
            found: "b".to_string(),
            line: 1
        }
    );
    assert_eq!(
        Template::parse("{{#}}x{{/}}").unwrap_err(),
        Error::EmptyTag { line: 1 }
    );
}

#[test]
fn test_partials_are_not_supported() {
    assert_eq!(
        Template::parse("{{> part}}").unwrap_err(),
        Error::PartialsUnsupported {
            name: "part".to_string(),
            line: 1
        }
    );
}

#[test]
fn test_a_map_or_list_has_no_text_form() {
    let mut c = Context::new();
    c.set("list", Value::List(vec![]));
    c.set("map", Value::Map(Default::default()));
    assert_eq!(
        render_error("{{list}}", &c),
        Error::NotText {
            name: "list".to_string(),
            line: 1
        }
    );
    assert_eq!(
        render_error("{{map}}", &c),
        Error::NotText {
            name: "map".to_string(),
            line: 1
        }
    );
}

#[test]
fn test_a_bool_renders_as_true_or_false() {
    let mut c = Context::new();
    c.set("t", Value::Bool(true));
    c.set("f", Value::Bool(false));
    assert_eq!(render("{{t}} {{f}}", &c), "true false");
}

#[test]
fn test_the_dot_outside_a_section_is_an_error() {
    assert_eq!(
        render_error("{{.}}", &Context::new()),
        Error::UnknownVariable {
            name: ".".to_string(),
            line: 1
        }
    );
}

#[test]
fn test_lines_are_counted_across_text_and_tags() {
    assert_eq!(
        render_error("1\n2\n{{#a}}\n4\n{{b}}\n{{/a}}", &{
            let mut c = Context::new();
            c.set("a", Value::Bool(true));
            c
        }),
        Error::UnknownVariable {
            name: "b".to_string(),
            line: 5
        }
    );
}

#[test]
fn test_an_empty_partial_tag_is_an_empty_tag() {
    assert_eq!(
        Template::parse("{{>}}").unwrap_err(),
        Error::EmptyTag { line: 1 }
    );
    assert_eq!(
        Template::parse("{{> }}").unwrap_err(),
        Error::EmptyTag { line: 1 }
    );
}

#[test]
fn test_the_entries_are_every_name_with_its_text_groups_dotted() {
    let mut inner = std::collections::BTreeMap::new();
    inner.insert("author".to_string(), Value::Text("Ada".to_string()));
    inner.insert("year".to_string(), Value::Text("2026".to_string()));
    let mut c = context(&[("b", "2"), ("a", "1")]);
    c.set("flag", Value::Bool(true));
    c.set("commit", Value::Map(inner));
    c.set("list", Value::List(vec![]));
    assert_eq!(
        c.entries(),
        [
            ("a".to_string(), "1".to_string()),
            ("b".to_string(), "2".to_string()),
            ("commit.author".to_string(), "Ada".to_string()),
            ("commit.year".to_string(), "2026".to_string()),
            ("flag".to_string(), "true".to_string()),
        ]
    );
}
