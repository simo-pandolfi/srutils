// srparams - parameter keys and neutral parameter interfaces
// Copyright (c) 2026 Simone Pandolfi
//
// SPDX-License-Identifier: MIT OR Apache-2.0

//! Checks on a project's parameter ids, for its tests (plan 03, step 3).

use std::collections::HashMap;

use crate::key::ParamKey;

/// The 31-bit number a host sees for a parameter id.
///
/// A copy of nice-plug 0.4.2 `wrapper::util::hash_param_id` (not public
/// there): a Rabin fingerprint of the id's bytes, without the top bit, which
/// VST3 reserves for the host's own parameters. CLAP and VST3 identify a
/// parameter by this number; two ids with the same number would be one
/// parameter for the host.
pub fn hash_param_id(id: &str) -> u32 {
    let mut hash: u32 = 0;
    for byte in id.bytes() {
        hash = hash.wrapping_mul(31).wrapping_add(u32::from(byte));
    }
    hash & !(1 << 31)
}

/// The problems of a list of ids: ids outside the convention, duplicate ids,
/// different ids with the same 31-bit hash. Empty if none.
pub fn check_ids<'a>(ids: impl IntoIterator<Item = &'a str>) -> Vec<String> {
    let mut problems = Vec::new();
    let mut seen: HashMap<&str, ()> = HashMap::new();
    let mut hashes: HashMap<u32, &str> = HashMap::new();
    for id in ids {
        if let Err(e) = ParamKey::parse(id) {
            problems.push(format!("'{id}': {e}"));
        }
        if seen.insert(id, ()).is_some() {
            problems.push(format!("'{id}': duplicate id"));
            continue;
        }
        if let Some(other) = hashes.insert(hash_param_id(id), id) {
            problems.push(format!("'{id}' and '{other}': same 31-bit hash"));
        }
    }
    problems
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hash_matches_the_algorithm() {
        // "ab": (97 * 31) + 98 = 3105.
        assert_eq!(hash_param_id("ab"), 3105);
        // The top bit is always cleared.
        assert_eq!(hash_param_id(&"z".repeat(40)) >> 31, 0);
    }

    #[test]
    fn problems_are_reported() {
        assert!(check_ids(["seq.on", "pe78tonal[1].vr4"]).is_empty());
        let p = check_ids(["seq.on", "seq.on", "seq_on"]);
        assert_eq!(p.len(), 2, "{p:?}");
        // "Aa" and "BB" share the Java-style hash: 65*31+97 = 66*31+66 = 2112.
        let p = check_ids(["m.Aa", "m.BB"]);
        assert!(p.iter().any(|s| s.contains("same 31-bit hash")), "{p:?}");
    }
}
