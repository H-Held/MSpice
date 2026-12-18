// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The LoHuWiKa Authors
//! Splitting a program into parts that need nothing from each other, for several cores.
//!
//! A statement always computes the same bits, whichever core runs it and in whatever order,
//! as long as its inputs are ready. So the split changes the speed and never the result.

use super::code::{Finish, Slot, Stmt};
use std::collections::HashMap;

/// `first[k]` run side by side, then `middle` on one core, then `last[k]` side by side.
pub(super) struct Split {
    pub first: Vec<Vec<Stmt>>,
    pub middle: Vec<Stmt>,
    pub last: Vec<Vec<Stmt>>,
}

/// About the cycles of a statement.
pub(super) fn cost(s: &Stmt) -> usize {
    let lin: usize = s.lin.iter().map(|l| if l.0 == 0 { 1 } else { 2 }).sum();
    let finish = match s.finish {
        Finish::Plain => 0,
        Finish::Times(_) => 1,
        Finish::Recip => 6,
    };
    2 + lin + 2 * s.prod.len() + finish
}

fn root(parent: &mut [usize], mut k: usize) -> usize {
    while parent[k] != k {
        parent[k] = parent[parent[k]];
        k = parent[k];
    }
    k
}

/// Join statements with the statements in `links` (their positions, all earlier in `order`)
/// while a group stays below `limit`. `None`: the statement is in no group, nor is anything
/// that depends on it.
fn groups(
    order: &[usize],
    links: &[Vec<usize>],
    costs: &[usize],
    free: &dyn Fn(usize) -> bool,
    limit: usize,
) -> Vec<Option<usize>> {
    let n = links.len();
    let mut parent: Vec<usize> = (0..n).collect();
    let mut size = costs.to_vec();
    let mut grouped = vec![false; n];
    for &k in order {
        if !free(k) || links[k].iter().any(|&l| !grouped[l]) {
            continue;
        }
        let mut near: Vec<usize> = links[k].iter().map(|&l| root(&mut parent, l)).collect();
        near.sort_unstable();
        near.dedup();
        let total = costs[k] + near.iter().map(|&g| size[g]).sum::<usize>();
        if total > limit && !near.is_empty() {
            continue;
        }
        grouped[k] = true;
        for g in near {
            parent[g] = k;
        }
        size[k] = total;
    }
    (0..n)
        .map(|k| grouped[k].then(|| root(&mut parent, k)))
        .collect()
}

/// Groups to `parts` lists of about equal cost, the largest group first.
fn pack(group: &[Option<usize>], costs: &[usize], parts: usize) -> Vec<Option<usize>> {
    let mut size: HashMap<usize, usize> = HashMap::new();
    for (g, c) in group.iter().zip(costs) {
        if let Some(g) = g {
            *size.entry(*g).or_default() += c;
        }
    }
    let mut by_size: Vec<(usize, usize)> = size.into_iter().map(|(g, c)| (c, g)).collect();
    by_size.sort_unstable_by_key(|&(c, g)| (std::cmp::Reverse(c), g));
    let mut load = vec![0; parts];
    let mut home = HashMap::new();
    for (c, g) in by_size {
        let least = (0..parts).min_by_key(|&p| (load[p], p)).unwrap_or(0);
        load[least] += c;
        home.insert(g, least);
    }
    group.iter().map(|g| g.map(|g| home[&g])).collect()
}

/// Cost of the slowest core over the three phases.
pub(super) fn span(s: &Split) -> usize {
    let total = |v: &[Stmt]| v.iter().map(cost).sum::<usize>();
    let top = |v: &[Vec<Stmt>]| v.iter().map(|p| total(p)).max().unwrap_or(0);
    top(&s.first) + total(&s.middle) + top(&s.last)
}

/// Part of each statement in the first and in the last phase of the best split of `code` for
/// `parts` cores; `None` in both: the middle, on one core.
type Assigned = (Vec<Option<usize>>, Vec<Option<usize>>);

fn assign(code: &[Stmt], parts: usize) -> Assigned {
    let n = code.len();
    let costs: Vec<usize> = code.iter().map(cost).collect();
    let mut written: HashMap<Slot, usize> = HashMap::new();
    let mut inputs: Vec<Vec<usize>> = Vec::with_capacity(n);
    let mut users: Vec<Vec<usize>> = vec![Vec::new(); n];
    for (k, s) in code.iter().enumerate() {
        let mut read: Vec<Slot> = s
            .lin
            .iter()
            .chain(&s.prod)
            .flat_map(|p| [p.0, p.1])
            .collect();
        if let Finish::Times(f) = s.finish {
            read.push(f);
        }
        let mut from: Vec<usize> = read
            .iter()
            .filter_map(|r| written.get(r).copied())
            .collect();
        from.sort_unstable();
        from.dedup();
        for &f in &from {
            users[f].push(k);
        }
        inputs.push(from);
        written.insert(s.dst, k);
    }
    let total: usize = costs.iter().sum();
    let up: Vec<usize> = (0..n).collect();
    let down: Vec<usize> = (0..n).rev().collect();
    // Same as `span` of the split, from the costs alone.
    let span_of = |first: &[Option<usize>], last: &[Option<usize>]| {
        let (mut a, mut b, mut middle) = (vec![0; parts], vec![0; parts], 0);
        for k in 0..n {
            match (first[k], last[k]) {
                (Some(p), _) => a[p] += costs[k],
                (None, Some(p)) => b[p] += costs[k],
                _ => middle += costs[k],
            }
        }
        a.iter().max().unwrap_or(&0) + middle + b.iter().max().unwrap_or(&0)
    };
    let mut best: Option<(usize, Assigned)> = None;
    for pieces in [1, 2, 4, 8, 16, 32] {
        let limit = total / (parts * pieces);
        let first = groups(&up, &inputs, &costs, &|_| true, limit);
        let first = pack(&first, &costs, parts);
        let last = groups(&down, &users, &costs, &|k| first[k].is_none(), limit);
        let last = pack(&last, &costs, parts);
        let span = span_of(&first, &last);
        if best.as_ref().map_or(true, |b| span < b.0) {
            best = Some((span, (first, last)));
        }
    }
    best.map_or_else(|| (vec![None; n], vec![None; n]), |b| b.1)
}

/// Cores with work in the first phase of the best split of `code` for `parts` cores: the
/// independent blocks of LoHuWiKa#008 R1b, without building the split.
pub(super) fn blocks(code: &[Stmt], parts: usize) -> usize {
    let (first, _) = assign(code, parts);
    let mut used = vec![false; parts];
    for p in first.into_iter().flatten() {
        used[p] = true;
    }
    used.into_iter().filter(|&u| u).count()
}

/// The best split of `code` for `parts` cores.
pub(super) fn split(code: &[Stmt], parts: usize) -> Split {
    let (first, last) = assign(code, parts);
    let mut s = Split {
        first: vec![Vec::new(); parts],
        middle: Vec::new(),
        last: vec![Vec::new(); parts],
    };
    for (k, c) in code.iter().enumerate() {
        match (first[k], last[k]) {
            (Some(p), _) => s.first[p].push(c.clone()),
            (None, Some(p)) => s.last[p].push(c.clone()),
            _ => s.middle.push(c.clone()),
        }
    }
    s
}
