use anyhow::Context;

use crate::stats::DashboardStats;

pub fn render_html(stats: &DashboardStats) -> anyhow::Result<String> {
    let json = serde_json::to_string(stats).context("Failed to serialize stats to JSON")?;
    let template = include_str!("../template.html");
    Ok(template.replace("__STATS_JSON__", &json))
}
