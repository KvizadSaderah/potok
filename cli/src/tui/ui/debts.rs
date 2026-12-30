//! Drawing the screen. What is shared is in `mod.rs`, each screen its own file.
use super::*;

pub(super) fn draw_debts(frame: &mut Frame, area: Rect, app: &App) {
    let block = pane_focused(trs!("Debts · Enter — expand", "Долги · Enter — развернуть"), app.focus == Focus::List);
    let inner = block.inner(area);
    frame.render_widget(block, area);
    if app.debts.is_empty() {
        empty(frame, inner, trs!("no debts", "долгов нет"));
        return;
    }
    let width = inner.width as usize;
    // Preserve the amounts first; hide the chart on narrow terminals.
    let amount_width = app.debts.iter()
        .flat_map(|d| [d.remaining.to_string().chars().count(), d.issued.to_string().chars().count()])
        .max().unwrap_or(14).max(14);
    let direction_width = 10;
    let fixed = direction_width + 2 * amount_width + 6;
    let bar_width = if width >= fixed + 30 { 12 } else { 0 };
    let name_width = width.saturating_sub(fixed + if bar_width > 0 { bar_width + 2 } else { 0 }).max(1);
    let header = format!("{:<name_width$}  {:<direction_width$}  {:>amount_width$}  {:>amount_width$}",
        trs!("Who", "Кто"), trs!("Direction", "Кто должен"),
        trs!("Borrowed", "Выдано"), trs!("Remaining", "Остаток"));
    let mut header = vec![Span::styled(header, theme::label())];
    if bar_width > 0 {
        header.push(Span::styled(format!("  {:<bar_width$}", trs!("Repaid", "Погашено")), theme::label()));
    }
    let (from, to) = window(app.cursor(), app.debts.len(), (inner.height as usize).saturating_sub(1));
    let lines: Vec<Line> = app.debts[from..to]
        .iter()
        .enumerate()
        .map(|(offset, debt)| {
            let selected = from + offset == app.cursor();
            let closed = debt.remaining.minor() == 0;
            let who = match (closed, debt.direction.as_str()) {
                (true, _) => trs!("settled", "закрыт"),
                (false, "OWED_TO_ME") => trs!("owes me", "мне должен"),
                (false, _) => trs!("I owe", "я должен"),
            };
            let row = format!(
                "{:<name_width$}  {:<direction_width$}  {:>amount_width$}  {:>amount_width$}",
                fit(&debt.counterparty, name_width), who,
                debt.issued.to_string(), debt.remaining.to_string(),
            );
            let style = match (selected, closed) {
                (true, _) => theme::selected(),
                (false, true) => theme::label(),
                (false, false) => theme::value(),
            };
            let mut spans = vec![Span::styled(row, style)];
            if bar_width > 0 {
                // Progress grows as the debt is repaid; settled debts have a full bar.
                let left = bar(debt.issued.minor().saturating_sub(debt.remaining.minor()), debt.issued.minor(), bar_width);
                spans.push(Span::styled(format!("  {left}"), if selected { style } else { theme::tone(theme::good()) }));
            }
            Line::from(spans)
        })
        .collect();
    let mut all = vec![Line::from(header)];
    all.extend(lines);
    rows_of(frame, inner, all);
}
