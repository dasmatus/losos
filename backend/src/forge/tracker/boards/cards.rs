//! A board's cards, as issues of its project.

use super::super::store::{insert_ticket, Actor, NewTicket, Project};
use super::{date, mapped, remember, user_id, Board, Card, Report};
use crate::cloud::convert::Float;
use crate::forge::db::Store;
use losos_db::Connection;
use std::collections::HashMap;

mod card_parts;
use card_parts::CardParts;

/// A card's labels, assignees and comments.
pub(super) type CardRows = (Vec<i64>, Vec<String>, Vec<(String, String, i64)>);

pub(super) struct CardCopy;

impl CardCopy {
    pub(super) fn cards(
        store: &Store,
        cloud: &Connection,
        board: &Board,
        project: &Project,
        report: &mut Report,
    ) -> anyhow::Result<()> {
        let labels: HashMap<i64, (String, String)> = {
            let mut stmt =
                cloud.prepare("SELECT id, name, color FROM board_label WHERE board_id = ?1")?;
            let rows = stmt.query_map([board.id], |r| {
                let color: Option<String> = r.get(2)?;
                Ok((
                    r.get::<_, i64>(0)?,
                    (r.get::<_, String>(1)?, color.unwrap_or_default()),
                ))
            })?;
            rows.collect::<Result<_, _>>()?
        };
        let list: Vec<Card> = {
            let mut stmt = cloud.prepare(
                "SELECT c.id, c.column_id, c.position, c.title, c.description, c.due, c.link_repo,
                        c.link_number, c.archived, c.created, c.updated, c.done_at
                 FROM card c JOIN board_column col ON col.id = c.column_id
                 WHERE c.board_id = ?1 ORDER BY col.position, c.position, c.id",
            )?;
            let rows = stmt.query_map([board.id], |r| {
                let repo: Option<String> = r.get(6)?;
                let number: Option<i64> = r.get(7)?;
                Ok(Card {
                    id: r.get(0)?,
                    column_id: r.get(1)?,
                    position: r.get(2)?,
                    title: r.get(3)?,
                    description: r.get(4)?,
                    due: r.get(5)?,
                    link: repo.zip(number),
                    archived: r.get(8)?,
                    created: r.get(9)?,
                    updated: r.get(10)?,
                    done_at: r.get(11)?,
                })
            })?;
            rows.collect::<Result<_, _>>()?
        };
        for card in list {
            CardCopy::card_one(store, cloud, board, project, &labels, &card, report)?;
        }
        Ok(())
    }

    /// One card: an issue made for it, or the issue it was linked to moved.
    fn card_one(
        store: &Store,
        cloud: &Connection,
        board: &Board,
        project: &Project,
        labels: &HashMap<i64, (String, String)>,
        card: &Card,
        report: &mut Report,
    ) -> anyhow::Result<()> {
        let (card_labels, assignees, comments) = CardParts::card_rows(cloud, card.id)?;
        let mut people: Vec<i64> = Vec::new();
        for a in &assignees {
            if let Some(id) = user_id(store, a)? {
                people.push(id);
            }
        }
        let mut label_ids = Vec::new();
        for l in &card_labels {
            if let Some((name, color)) = labels.get(l) {
                let color = if color.is_empty() || color.starts_with('#') {
                    color.clone()
                } else {
                    format!("#{color}")
                };
                label_ids.push(store.ensure_label(project.id, name, &color)?);
            }
        }
        let owner_actor = Actor {
            id: user_id(store, &board.owner)?,
            name: board.owner.clone(),
        };
        let linked = CardParts::linked_ticket(store, card)?;
        let mut conn = store.conn();
        let tx = conn.transaction()?;
        if mapped(&tx, "card", card.id)?.is_some() {
            return Ok(());
        }
        let Some(state_id) = mapped(&tx, "column", card.column_id)? else {
            report.skipped.push(format!(
                "card {} ({}): its column has no state",
                card.id, card.title
            ));
            return Ok(());
        };
        let state_id = CardParts::settled_state(&tx, project, card, state_id)?;
        let sort = card.position.float() * 1024.0;
        if let Some(t) = linked {
            // The issue moves where the card was.
            super::super::store::apply_change(
                &tx,
                t.id,
                &super::super::store::Change {
                    state_id: (t.project_id == project.id).then_some(state_id),
                    sort: Some(sort),
                    due: card.due.map(|d| Some(date(d))).filter(|_| t.due.is_none()),
                    ..Default::default()
                },
                &owner_actor,
            )?;
            remember(&tx, "card", card.id, t.id)?;
            tx.commit()?;
            report.linked += 1;
            return Ok(());
        }
        let id = insert_ticket(
            &tx,
            project.id,
            &NewTicket {
                title: card.title.clone(),
                body: card.description.clone(),
                state_id: Some(state_id),
                assignee_id: people.first().copied(),
                labels: label_ids,
                due: card.due.map(date),
                ..Default::default()
            },
            &owner_actor,
            None,
        )?;
        CardParts::copy_history(&tx, id, card, sort, &people, comments, report)?;
        remember(&tx, "card", card.id, id)?;
        tx.commit()?;
        report.cards += 1;
        Ok(())
    }
}
