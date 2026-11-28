//! A sheet's routes laid out in its block, and the detent its route hears.

use super::*;

impl<D: DataSource> Presenter<D> {
    /// Each sheet's route that hears `detentchange` is told the word it rests
    /// at, when that word changed since it was last told: as it opened, was
    /// dragged, or its detents changed. How many it told, and the first error.
    pub(crate) fn tell_detents(&mut self, now: f64) -> (usize, Option<String>) {
        let mut owed = Vec::new();
        for sheet in &mut self.stage.sheets {
            let Some(word) = sheet.words.get(sheet.at).and_then(|w| w.first()) else {
                continue;
            };
            if sheet.heard.as_ref() != Some(word) {
                sheet.heard = Some(word.clone());
                owed.push((sheet.modal, word.clone()));
            }
        }
        let (mut told, mut error) = (0, None);
        for (modal, word) in owed {
            let Some(id) = self.host.kernel().node_by_key(modal).map(|n| n.id) else {
                continue;
            };
            if (self.host.runner().handlers_of(id)).contains(&exact_plan::EventKind::Detentchange) {
                told += 1;
                error = error.or(self.host.dispatch_at(id, Event::Detentchange(word), now));
            }
        }
        (told, error)
    }

    /// The routes in each sheet laid out in its block: the sheet's width
    /// and its tallest height (on a shell with no bars, the box its own
    /// route was laid out in); the rest given back theirs.
    pub(super) fn place_sheets(&mut self, stack: &[ViewId], kinds: &[Presented]) {
        let kernel = self.host.kernel();
        let (_, width) = self.sheet_span();
        let mut blocks: Vec<(ViewId, HostBlock)> = Vec::new();
        for (index, route) in stack.iter().enumerate() {
            let Some(sheet_at) = sheet_of(kinds, index) else {
                continue;
            };
            let block = if self.stage_presents() {
                let Some(sheet) = (self.stage.sheets.iter()).find(|s| {
                    kernel
                        .node(stack[sheet_at])
                        .is_some_and(|n| n.key == s.modal)
                }) else {
                    continue;
                };
                let tallest = sheet.heights[sheet.heights.len() - 1];
                HostBlock {
                    tactic: Default::default(),
                    width: BlockAxis::Is(width),
                    height: BlockAxis::Is(tallest.round()),
                }
            } else {
                // A route pushed inside a sheet takes the box its sheet was
                // laid out in; the sheet's own keeps the author's.
                if index == sheet_at {
                    continue;
                }
                let Some(frame) = kernel.node(stack[sheet_at]).map(|n| n.frame) else {
                    continue;
                };
                HostBlock {
                    tactic: Default::default(),
                    width: BlockAxis::Is(frame.width),
                    height: BlockAxis::Is(frame.height),
                }
            };
            blocks.push((*route, block));
        }
        let mut changed = false;
        let before = std::mem::take(&mut self.stage.blocks);
        for id in before {
            if !blocks.iter().any(|(b, _)| *b == id) && self.host.kernel().host_block(id).is_some()
            {
                changed |= (self.host.runner_mut().kernel_mut())
                    .set_host_block(id, None)
                    .is_ok();
            }
        }
        for (id, block) in &blocks {
            if self.host.kernel().host_block(*id) != Some(*block) {
                match (self.host.runner_mut().kernel_mut()).set_host_block(*id, Some(*block)) {
                    Ok(()) => changed = true,
                    Err(e) => self.host.log(format!("sheet: {e:?}")),
                }
            }
        }
        self.stage.blocks = blocks.into_iter().map(|(id, _)| id).collect();
        if changed {
            if let Err(e) = self.host.layout_unauthored() {
                self.host.log(e);
            }
            self.dirty = true;
        }
    }
}
