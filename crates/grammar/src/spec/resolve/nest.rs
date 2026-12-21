//! The constructions that stand as `@NAME` inside another: which they are, and the limits on them (no
//! construction names itself, at most `MAX_NESTING` stand under one another).

use crate::spec::{parse_item, RawSym, Source};
use crate::MAX_NESTING;

impl Source {
    /// The indices of the constructions named by some `@NAME`, in the order they are first named. Errors name the
    /// line of the `seq` that holds the reference.
    pub(super) fn nested(&self) -> Result<Vec<usize>, String> {
        let mut refs: Vec<Vec<usize>> = Vec::new();
        let mut order: Vec<usize> = Vec::new();
        for c in &self.constructions {
            let mut mine = Vec::new();
            for word in c.seq.split_whitespace() {
                let RawSym::Name(name, _) = parse_item(word, c.seq_line)?.sym else { continue };
                let Some(inner) = name.strip_prefix('@') else { continue };
                let Some(at) = self.constructions.iter().position(|x| x.name == inner) else {
                    return Err(format!("line {}: @{inner} names no construction", c.seq_line));
                };
                mine.push(at);
                if !order.contains(&at) {
                    order.push(at);
                }
            }
            refs.push(mine);
        }
        let mut heights: Vec<Option<usize>> = vec![None; self.constructions.len()];
        for ci in 0..self.constructions.len() {
            self.height(ci, &refs, &mut heights, &mut Vec::new())?;
        }
        Ok(order)
    }

    /// How many constructions stand under one another below `ci` (0 when it holds none).
    fn height(&self, ci: usize, refs: &[Vec<usize>], memo: &mut [Option<usize>], stack: &mut Vec<usize>) -> Result<usize, String> {
        if let Some(h) = memo[ci] {
            return Ok(h);
        }
        let c = &self.constructions[ci];
        if stack.contains(&ci) {
            return Err(format!("line {}: construction {} names itself through @NAME", c.seq_line, c.name));
        }
        stack.push(ci);
        let mut height = 0;
        for &inner in &refs[ci] {
            height = height.max(1 + self.height(inner, refs, memo, stack)?);
        }
        stack.pop();
        if height > MAX_NESTING {
            return Err(format!("line {}: construction {} nests more than {MAX_NESTING} constructions under one another", c.seq_line, c.name));
        }
        memo[ci] = Some(height);
        Ok(height)
    }
}
