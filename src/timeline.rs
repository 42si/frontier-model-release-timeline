//! The film's clock: one second of film is one month of calendar, at constant speed.

use crate::calendar::Date;
use crate::data::Dataset;

/// Seconds of prologue before the calendar starts. Two bars of the score.
const PROLOGUE: f64 = 4.0;
/// When each of the two opening lines begins to appear, and when it has gone.
pub const OPENING: [(f64, f64); 2] = [(0.3, PROLOGUE - 1.5), (PROLOGUE - 1.5, PROLOGUE + 1.8)];
/// Same-day models erupt this far apart, in seconds, so that each one is seen and heard.
const STAGGER: f64 = 0.0625;

pub struct Timeline {
    pub first_day: Date,
    /// Film time of 1 January of the first year.
    pub start: f64,
    /// Film time at which the observation window ends and the ring stops.
    pub stop: f64,
    /// The first tick of the clock after the stop. The ending is timed from here.
    pub rest: f64,
    pub ending: Ending,
    pub duration: f64,
    /// Days in all calendar years shown: one lap of the ring.
    pub lap_days: f64,
    pub days_per_second: f64,
    pub eruptions: Vec<Eruption>,
}

/// Film times after the stop.
#[derive(Clone, Copy, Debug)]
pub struct Ending {
    /// The yearly figures appear one after another, a second each.
    pub years: f64,
    /// The two closing lines.
    pub closing: [f64; 2],
    /// The camera falls through the ring.
    pub fall: f64,
    /// Out of the dark comes the first image again, and the title.
    pub title: f64,
    pub fade: f64,
}

/// One model's appearance, in the order of the dataset.
#[derive(Clone, Copy, Debug)]
pub struct Eruption {
    pub time: f64,
    /// Days since the first day of the ring.
    pub day: f64,
    /// Place among the models of the same date: 0 of 1, 0 of 3, 1 of 3 …
    pub rank: usize,
    pub same_day: usize,
}

impl Timeline {
    pub fn new(data: &Dataset) -> Self {
        let (first_year, last_year) = (data.start_date.year(), data.end_date.year());
        let first_day = Date::new_year(first_year);
        let lap_days = f64::from(Date::new_year(last_year + 1).days_since(first_day));
        let lap_seconds = f64::from(last_year + 1 - first_year) * 12.0;
        let days_per_second = lap_days / lap_seconds;
        let film_time = |day: f64| PROLOGUE + day / days_per_second;

        let stop = film_time(f64::from(data.end_date.days_since(first_day) + 1));

        let mut eruptions = Vec::with_capacity(data.releases.len());
        for launch in data.releases.chunk_by(|a, b| a.date == b.date) {
            let (day, same_day) = (f64::from(launch[0].date.days_since(first_day)), launch.len());
            // Models of the last day keep closer together, to be out before the stop.
            let step = STAGGER.min((stop - film_time(day) - 0.01) / same_day as f64);
            eruptions.extend((0..same_day).map(|rank| Eruption { time: film_time(day) + rank as f64 * step, day, rank, same_day }));
        }

        let rest = (stop - 1e-6).ceil();
        let years = rest + 2.0;
        let told = years + data.years().iter().filter(|y| y.models > 0).count() as f64;
        Self {
            first_day,
            start: PROLOGUE,
            stop,
            rest,
            ending: Ending { years, closing: [told + 1.5, told + 4.0], fall: told + 5.5, title: told + 8.0, fade: told + 12.6 },
            duration: told + 14.0,
            lap_days,
            days_per_second,
            eruptions,
        }
    }

    /// The calendar position at the top of the ring, in days since the first day.
    pub fn day_at(&self, time: f64) -> f64 {
        (time.clamp(self.start, self.stop) - self.start) * self.days_per_second
    }

    /// Film time at which the calendar reaches `date`.
    pub fn time_of(&self, date: Date) -> f64 {
        self.start + f64::from(date.days_since(self.first_day)) / self.days_per_second
    }

    pub fn is_turning(&self, time: f64) -> bool {
        (self.start..self.stop).contains(&time)
    }
}

#[cfg(test)]
mod tests {
    use expect_test::expect;

    use super::*;
    use crate::data::fixture;

    #[test]
    fn clock() {
        let data = fixture();
        let timeline = Timeline::new(&data);
        let rows =
            data.releases.iter().zip(&timeline.eruptions).map(|(r, e)| format!("{:7.3}  {} of {}  {}  {}\n", e.time, e.rank + 1, e.same_day, r.date, r.name));
        let Timeline { start, stop, rest, ending, duration, lap_days, .. } = &timeline;
        expect![[r#"
            4 to 21.959, then 22: Ending { years: 24.0, closing: [27.5, 30.0], fall: 31.5, title: 34.0, fade: 38.6 }, 40; 731 days
              5.313  1 of 1  2024-02-10  Alder 1
              7.973  1 of 2  2024-05-01  Birch 1
              8.035  2 of 2  2024-05-01  Cedar 1
             14.637  1 of 1  2024-11-20  Dogwood 1
             16.476  1 of 1  2025-01-15  Elm 1
             18.019  1 of 3  2025-03-03  Alder 2
             18.082  2 of 3  2025-03-03  Birch 2
             18.144  3 of 3  2025-03-03  Dogwood 2
             21.631  1 of 1  2025-06-21  Cedar 2
             21.926  1 of 1  2025-06-30  Elm 2
        "#]]
        .assert_eq(&format!("{start} to {stop:.3}, then {rest}: {ending:?}, {duration}; {lap_days} days\n{}", rows.collect::<String>()));
    }

    #[test]
    fn the_ending_follows_the_stop() {
        let mut data = fixture();
        let first = data.releases[0].date;
        for days in 0..2500 {
            data.end_date = first.plus_days(days);
            data.releases = fixture().releases.into_iter().filter(|r| r.date <= data.end_date).collect();
            let timeline = Timeline::new(&data);
            assert!(timeline.eruptions.iter().is_sorted_by(|a, b| a.time < b.time) && timeline.eruptions.iter().all(|e| e.time < timeline.stop));
            let Ending { years, closing, fall, title, fade } = timeline.ending;
            assert!(timeline.rest.fract() == 0.0 && (-1e-5..1.0).contains(&(timeline.rest - timeline.stop)), "{}", data.end_date);
            assert!([timeline.start, timeline.stop, years, closing[0], closing[1], fall, title, fade, timeline.duration].is_sorted());
            // Constant speed: a day is as long at the end as at the beginning.
            let day = f64::from(data.end_date.days_since(timeline.first_day));
            assert!((timeline.day_at(timeline.time_of(data.end_date)) - day).abs() < 1e-6);
        }
    }
}
