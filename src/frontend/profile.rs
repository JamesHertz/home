use serde::Deserialize;
use std::collections::BTreeMap;
use askama::Template;

#[derive(Debug, Deserialize)]
#[serde(untagged)]
pub enum Either<L, R> {
    Left(L),
    Right(R),
}

#[derive(Debug, Deserialize)]
struct Position {
    position    : String,
    institution : String,
    duration    : Either<String, Vec<String>>,
    description : String,
    tags : Option<Vec<String>>
    // meta : Option<BTreeMap<String, String>>
}

#[derive(Debug, Deserialize)]
struct SocialMedia {
    github   : String,
    linkedin : String
}

#[derive(Debug, Deserialize, Template)]
#[template(path = "front_page.txt", escape = "html")]
struct Profile {
    bio : String,
    search_meta : BTreeMap<String, String>,
    media : SocialMedia,
    career: Vec<Position>,
    education: Vec<Position>
}

mod filters {
    static MONTHS : [&str; 12] =  [
        "Jan",  "Feb", "Mar", "Apr",
        "May",  "Jun", "Jul", "Aug",
        "Sept", "Oct", "Nov", "Dec",
    ];

    #[askama::filter_fn]
    pub fn format_time(
        time: &str,
        _: &dyn askama::Values,
    ) -> askama::Result<String> {
        let parts: Vec<&str> = time.split('-').collect();
        if parts.len() != 2 {
            return Err(askama::Error::Custom(
                format!("invalid date {time:?}, expected YYYY-MM").into(),
            ));
        }

        let idx: usize = parts[1].parse().map_err(|_| {
            askama::Error::Custom(format!("invalid month in {time:?}").into())
        })?;

        if idx > 12 || idx == 0 {
            return Err(askama::Error::Custom(
                format!("month out of range: {idx}").into(),
            ));
        }

        Ok(format!("{} {}", MONTHS[idx - 1], parts[0]))
    }

    #[askama::filter_fn]
    pub fn is_now(time: &str, _: &dyn askama::Values) -> askama::Result<bool> {
        Ok(time == "now")
    }

    use pulldown_cmark::{html, Event, Options, Parser, Tag, TagEnd};

    #[askama::filter_fn]
    pub fn render_markdown(markdown: &str, _: &dyn askama::Values) -> askama::Result<String> {
        // TODO: do some more research in here :)
        let events = Parser::new_ext(markdown, Options::empty()).filter_map(|ev| {
            match ev {
                Event::Start(Tag::Strong | Tag::Link { .. } | Tag::Paragraph)
                    | Event::End(TagEnd::Strong | TagEnd::Link | TagEnd::Paragraph) => Some(ev),

                // Drop every other tag wrapper, keep the text inside it
                Event::Start(_) | Event::End(_) => None,

                // Raw HTML and inline code become plain text (push_html escapes Text)
                Event::Html(t) | Event::InlineHtml(t) | Event::Code(t) => Some(Event::Text(t)),

                // Text, SoftBreak, HardBreak, etc.
                other => Some(other),
            }
        });

        let mut output = String::new();
        html::push_html(&mut output, events);
        Ok(output)
    }
    // pub fn format_time(
    //     time : &str) -> String {
    //     let parts : Vec<&str> = time.split("-").collect();
    //     assert!(parts.len() == 2, "invalid datime");
    //
    //     let idx = parts[1].parse::<usize>().expect("invalid month");
    //     assert!(idx > 0 && idx <= 12, "invalid month");
    //
    //     format!("{} {}", MONTHS[idx], parts[0])
    // }
}

static PROFILE_DATA : &str = include_str!("../../resources/profile.yaml");
pub fn render_profile() -> String {
    let profile : Profile = serde_yml::from_str(PROFILE_DATA).unwrap();
    let content = profile.render().unwrap();
    std::fs::write("index.html", &content).unwrap();
    content
}
