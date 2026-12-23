//! Every sentence of the film, shared by the picture and the captions.

use crate::data::Dataset;

pub struct Script {
    pub opening: [String; 2],
    pub closing: [String; 2],
    pub title: String,
    pub credits: [String; 3],
}

impl Script {
    pub fn new(data: &Dataset) -> Self {
        let (labs, years, models) = (data.labs.len(), data.years().len(), data.releases.len());
        let index = &data.capability;
        Self {
            opening: [
                format!("{} labs. {} year{}. {models} frontier model{}.", spelled(labs), spelled(years), plural(years), plural(models)),
                "One second is one month.".into(),
            ],
            closing: [format!("At this pace, the next one is {} away.", days(data.pace().round())), "It may already be here.".into()],
            title: data.title.to_uppercase(),
            credits: [
                format!("{models} frontier AI model{}, {}", plural(models), data.span()),
                "Dates: official announcements".into(),
                format!("Beam height: {}, {}, {}", index.index, index.publisher, index.license),
            ],
        }
    }
}

pub fn days(count: f64) -> String {
    format!("{count:.0} day{}", if count == 1.0 { "" } else { "s" })
}

fn plural(n: usize) -> &'static str {
    if n == 1 { "" } else { "s" }
}

fn spelled(n: usize) -> String {
    const NUMBERS: [&str; 10] = ["No", "One", "Two", "Three", "Four", "Five", "Six", "Seven", "Eight", "Nine"];
    NUMBERS.get(n).map_or_else(|| n.to_string(), |word| (*word).to_string())
}
