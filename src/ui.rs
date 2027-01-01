use maud::{html, Html};

use serde::Deserialize;
use std::collections::BTreeMap;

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

#[derive(Debug, Deserialize)]
pub struct Profile {
    bio : String,
    search_meta : BTreeMap<String, String>,
    media : SocialMedia,
    career: Vec<Position>,
    education: Vec<Position>
}

static MONTHS : [&str; 12] =  [
    "Jan",  "Feb", "Mar", "Apr",
    "May",  "Jun", "Jul", "Aug",
    "Sept", "Oct", "Nov", "Dec",
];

pub fn format_time(time: &str) -> String {
    let parts: Vec<&str> = time.split('-').collect();
    if parts.len() != 2 {
        panic!("invalid date {time:?}, expected YYYY-MM");
    }

    let idx: usize = parts[1].parse().unwrap_or_else(|_| {
		panic!("invalid month in {time:?}")
    });

    if idx > 12 || idx == 0 {
		panic!("month out of range: {idx}")
    }

    format!("{} {}", MONTHS[idx - 1], parts[0])
}

pub fn render_markdown(markdown: &str) -> Html {
    use pulldown_cmark::{html, Event, Options, Parser, Tag, TagEnd};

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
    Html::from_already_escaped(output)
}

fn render_position(position : &Position) -> Html {
    let duration = match &position.duration {
        Either::Left(start_time) => format!("{} - <b>now</b>", format_time(start_time)),
        Either::Right(duration) => {
            assert_eq!(duration.len(), 2);
            let (start, end) = (&duration[0], &duration[1]);
            if start == end {
                format_time(start)
            } else {
                format!("{} - {}", format_time(start), format_time(end))
            }
        }
    };

    html! {
        div.tp-position {
            div.tp-name { (&position.position) }
            div.tp-dashboard {
                div.tp-meta {
                    span { (&position.institution) }
                    span { (Html::from_already_escaped(duration)) } 
                }
                div.tp-description {
                    span { (render_markdown(&position.description)) } 

                @if let Some(tags) = &position.tags {
                    div.home-tags {
                        @for tag in tags {
                            span.tag data-tag=(&tag.to_lowercase()) { (tag) }
                        }
                    }
                }
                }
            }
        }
    }
}

fn render_timeline(timeline : &Vec<Position>) -> Html {
    html! { 
        div.timeline {
            div.timeline-bar {}
            div.timeline-positions {
                @for position in timeline {
                    (render_position(position))
                }
            }
        }
    }
}

pub fn render_home_page(profile : &Profile) -> Html {
    html!{
        (maud::DOCTYPE)
        head {
            meta name="viewport" content="width=device-width, initial-scale=1.0" { }
            link rel="icon" sizes="32x32" href="favicon.ico" {}
            link rel="stylesheet" href="/static/css/index.css" {}
		    base target="_blank" {}
            @for (key, value) in profile.search_meta.iter() {
                meta key=(key) content=(value) {}
            }
            title { "Jh's Webpage" }
        }
        body {
            header {
                div {
                    img.logo src="/static/img/logo.svg" {}
                    a.icons.cv       href="/static/assets/cv.pdf" title="Download my CV" {}
                    a.icons.github   href=(&profile.media.github) {}
                    a.icons.linkedin href=(&profile.media.linkedin) {}
                }

                div.small-description {
                    (render_markdown(&profile.bio))
                }
            }

            main.profile {
                section.career {
                    h2 { "Career" }
                    (render_timeline(&profile.career))
                }

                section.education {
                    h2 { "Education" }
                    (render_timeline(&profile.education))
                }
            }

            footer.p-footer {
                div { "© 2026 James Hertz. All Rights Reserved." }
            }
        }
    }
}
