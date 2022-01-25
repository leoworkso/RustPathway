use crate::event::ChainEvent;

pub struct Insight {
    pub headline: String,
    pub body: String,
}

pub fn render_insights(events: &[ChainEvent]) -> Vec<Insight> {
    events
        .iter()
        .map(|event| Insight {
            headline: format!("{} ping", event.source),
            body: format!("Observed {} seconds of confidence", event.confidence.as_secs()),
        })
        .collect()
}
