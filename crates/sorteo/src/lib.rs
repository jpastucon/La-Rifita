//! Verifiable raffle engine for La Rifita.
//!
//! Implements a deterministic, independently verifiable draw protocol:
//! seal a ticket list, combine its hash with a drand beacon, and compute
//! winners via rejection sampling. The same inputs always produce the
//! same output, so anyone can verify the result.

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::HashSet;
use std::fmt;
use std::time::{SystemTime, UNIX_EPOCH};

const ALTERNATES_PER_PRIZE: u32 = 2;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Ticket {
    pub number: u32,
    pub alias: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SealedList {
    hash: [u8; 32],
    tickets: Vec<Ticket>,
    sealed_at: i64,
}

impl SealedList {
    pub fn hash(&self) -> &[u8; 32] {
        &self.hash
    }

    pub fn tickets(&self) -> &[Ticket] {
        &self.tickets
    }

    pub fn sealed_at(&self) -> i64 {
        self.sealed_at
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct DrandBeacon {
    pub round: u64,
    pub randomness: [u8; 32],
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct PrizeResult {
    pub prize_index: u32,
    pub winner: Ticket,
    pub alternates: Vec<Ticket>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DrawResult {
    sealed_list_hash: [u8; 32],
    beacon: DrandBeacon,
    results: Vec<PrizeResult>,
    drawn_at: i64,
}

impl DrawResult {
    pub fn sealed_list_hash(&self) -> &[u8; 32] {
        &self.sealed_list_hash
    }

    pub fn beacon(&self) -> &DrandBeacon {
        &self.beacon
    }

    pub fn results(&self) -> &[PrizeResult] {
        &self.results
    }

    pub fn drawn_at(&self) -> i64 {
        self.drawn_at
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DrawError {
    EmptyList,
    NotEnoughTickets {
        required: usize,
        available: usize,
    },
    DuplicateTicketNumber(u32),
    HashMismatch {
        expected: [u8; 32],
        actual: [u8; 32],
    },
}

impl fmt::Display for DrawError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            DrawError::EmptyList => write!(f, "ticket list is empty"),
            DrawError::NotEnoughTickets {
                required,
                available,
            } => {
                write!(f, "not enough tickets: need {required}, have {available}")
            }
            DrawError::DuplicateTicketNumber(n) => {
                write!(f, "duplicate ticket number: {n}")
            }
            DrawError::HashMismatch { .. } => {
                write!(f, "sealed list hash does not match recomputed hash")
            }
        }
    }
}

impl std::error::Error for DrawError {}

fn compute_list_hash(tickets: &[Ticket]) -> [u8; 32] {
    let mut sorted: Vec<&Ticket> = tickets.iter().collect();
    sorted.sort_by_key(|t| t.number);

    let mut hasher = Sha256::new();
    for ticket in &sorted {
        let entry = format!("{}:{}\n", ticket.number, ticket.alias);
        hasher.update(entry.as_bytes());
    }
    hasher.finalize().into()
}

fn pick_position(
    randomness: &[u8; 32],
    list_hash: &[u8; 32],
    prize_k: u32,
    counter: u32,
    n: u64,
) -> Option<u64> {
    let mut hasher = Sha256::new();
    hasher.update(randomness);
    hasher.update(list_hash);
    hasher.update(prize_k.to_be_bytes());
    hasher.update(counter.to_be_bytes());
    let digest: [u8; 32] = hasher.finalize().into();

    let raw = u64::from_be_bytes(digest[..8].try_into().unwrap());

    let reject_above = u64::MAX - u64::MAX % n;
    if raw >= reject_above {
        return None;
    }

    Some(raw % n)
}

pub fn seal_list(tickets: Vec<Ticket>) -> Result<SealedList, DrawError> {
    if tickets.is_empty() {
        return Err(DrawError::EmptyList);
    }

    let mut seen = HashSet::new();
    for ticket in &tickets {
        if !seen.insert(ticket.number) {
            return Err(DrawError::DuplicateTicketNumber(ticket.number));
        }
    }

    let hash = compute_list_hash(&tickets);

    let sealed_at = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs() as i64;

    Ok(SealedList {
        hash,
        tickets,
        sealed_at,
    })
}

pub fn draw(
    sealed: &SealedList,
    beacon: &DrandBeacon,
    prize_count: u32,
) -> Result<DrawResult, DrawError> {
    let n = sealed.tickets.len();
    let required = prize_count as usize * (1 + ALTERNATES_PER_PRIZE as usize);
    if required > n {
        return Err(DrawError::NotEnoughTickets {
            required,
            available: n,
        });
    }

    let mut sorted_tickets: Vec<&Ticket> = sealed.tickets.iter().collect();
    sorted_tickets.sort_by_key(|t| t.number);

    let mut used_indices: HashSet<u64> = HashSet::new();
    let mut results = Vec::with_capacity(prize_count as usize);

    for k in 0..prize_count {
        let mut counter: u32 = 0;
        let winner_idx;

        loop {
            match pick_position(&beacon.randomness, &sealed.hash, k, counter, n as u64) {
                Some(pos) if !used_indices.contains(&pos) => {
                    winner_idx = pos;
                    break;
                }
                _ => {
                    counter = counter.checked_add(1).expect("counter overflow");
                }
            }
        }
        used_indices.insert(winner_idx);

        let mut alternates = Vec::with_capacity(ALTERNATES_PER_PRIZE as usize);
        for _ in 0..ALTERNATES_PER_PRIZE {
            counter = counter.checked_add(1).expect("counter overflow");
            loop {
                match pick_position(&beacon.randomness, &sealed.hash, k, counter, n as u64) {
                    Some(pos) if !used_indices.contains(&pos) => {
                        used_indices.insert(pos);
                        alternates.push(sorted_tickets[pos as usize].clone());
                        break;
                    }
                    _ => {
                        counter = counter.checked_add(1).expect("counter overflow");
                    }
                }
            }
        }

        results.push(PrizeResult {
            prize_index: k,
            winner: sorted_tickets[winner_idx as usize].clone(),
            alternates,
        });
    }

    let drawn_at = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs() as i64;

    Ok(DrawResult {
        sealed_list_hash: sealed.hash,
        beacon: beacon.clone(),
        results,
        drawn_at,
    })
}

pub fn verify(
    sealed_hash: &[u8; 32],
    tickets: &[Ticket],
    beacon: &DrandBeacon,
    prize_count: u32,
) -> Result<DrawResult, DrawError> {
    if tickets.is_empty() {
        return Err(DrawError::EmptyList);
    }

    let recomputed = compute_list_hash(tickets);
    if recomputed != *sealed_hash {
        return Err(DrawError::HashMismatch {
            expected: *sealed_hash,
            actual: recomputed,
        });
    }

    let sealed = SealedList {
        hash: *sealed_hash,
        tickets: tickets.to_vec(),
        sealed_at: 0,
    };

    draw(&sealed, beacon, prize_count)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn make_tickets(count: u32) -> Vec<Ticket> {
        (1..=count)
            .map(|n| Ticket {
                number: n,
                alias: format!("user_{n}"),
            })
            .collect()
    }

    fn test_beacon() -> DrandBeacon {
        DrandBeacon {
            round: 1000,
            randomness: [
                0xab, 0xcd, 0xef, 0x01, 0x23, 0x45, 0x67, 0x89, 0xab, 0xcd, 0xef, 0x01, 0x23, 0x45,
                0x67, 0x89, 0x11, 0x22, 0x33, 0x44, 0x55, 0x66, 0x77, 0x88, 0x99, 0xaa, 0xbb, 0xcc,
                0xdd, 0xee, 0xff, 0x00,
            ],
        }
    }

    #[test]
    fn seal_list_produces_correct_hash() {
        let tickets = vec![
            Ticket {
                number: 2,
                alias: "bob".into(),
            },
            Ticket {
                number: 1,
                alias: "alice".into(),
            },
        ];

        let sealed = seal_list(tickets).unwrap();

        let mut hasher = Sha256::new();
        hasher.update(b"1:alice\n");
        hasher.update(b"2:bob\n");
        let expected: [u8; 32] = hasher.finalize().into();

        assert_eq!(*sealed.hash(), expected);
    }

    #[test]
    fn seal_list_rejects_empty() {
        let result = seal_list(vec![]);
        assert_eq!(result.unwrap_err(), DrawError::EmptyList);
    }

    #[test]
    fn seal_list_rejects_duplicates() {
        let tickets = vec![
            Ticket {
                number: 1,
                alias: "alice".into(),
            },
            Ticket {
                number: 1,
                alias: "bob".into(),
            },
        ];
        assert_eq!(
            seal_list(tickets).unwrap_err(),
            DrawError::DuplicateTicketNumber(1)
        );
    }

    #[test]
    fn draw_is_deterministic() {
        let tickets = make_tickets(20);
        let sealed = seal_list(tickets).unwrap();
        let beacon = test_beacon();

        let result1 = draw(&sealed, &beacon, 3).unwrap();
        let result2 = draw(&sealed, &beacon, 3).unwrap();

        assert_eq!(result1.results(), result2.results());
    }

    #[test]
    fn draw_fails_not_enough_tickets() {
        let tickets = make_tickets(5);
        let sealed = seal_list(tickets).unwrap();
        let beacon = test_beacon();

        let result = draw(&sealed, &beacon, 3);
        assert!(matches!(
            result,
            Err(DrawError::NotEnoughTickets {
                required: 9,
                available: 5
            })
        ));
    }

    #[test]
    fn verify_matches_draw() {
        let tickets = make_tickets(50);
        let sealed = seal_list(tickets.clone()).unwrap();
        let beacon = test_beacon();

        let draw_result = draw(&sealed, &beacon, 5).unwrap();
        let verify_result = verify(sealed.hash(), &tickets, &beacon, 5).unwrap();

        assert_eq!(draw_result.results(), verify_result.results());
    }

    #[test]
    fn verify_rejects_tampered_list() {
        let tickets = make_tickets(10);
        let sealed = seal_list(tickets).unwrap();
        let beacon = test_beacon();
        let hash = *sealed.hash();

        let mut tampered = make_tickets(10);
        tampered[0].alias = "hacker".into();

        let result = verify(&hash, &tampered, &beacon, 1);
        assert!(matches!(result, Err(DrawError::HashMismatch { .. })));
    }

    // CRITICAL — Modality C isolation rule:
    // The sorteo engine must not have access to donation data. Ticket intentionally
    // contains ONLY number and alias. Adding any field causes a compile error here
    // (struct literal without ..Default) and fails the serialization field check.
    #[test]
    fn ticket_has_no_donation_data() {
        let ticket = Ticket {
            number: 1,
            alias: "test".into(),
        };

        // Exhaustive struct literal — adding a field to Ticket breaks compilation.
        let _ = Ticket {
            number: ticket.number,
            alias: ticket.alias,
        };

        let json = serde_json::to_value(&Ticket {
            number: 1,
            alias: "x".into(),
        })
        .unwrap();
        let mut keys: Vec<&str> = json
            .as_object()
            .unwrap()
            .keys()
            .map(|k| k.as_str())
            .collect();
        keys.sort();
        assert_eq!(
            keys,
            vec!["alias", "number"],
            "Ticket must only have 'number' and 'alias' fields — no donation data (modality C rule)"
        );
    }

    #[test]
    fn alternates_are_distinct_from_winners_and_each_other() {
        let tickets = make_tickets(30);
        let sealed = seal_list(tickets).unwrap();
        let beacon = test_beacon();

        let result = draw(&sealed, &beacon, 3).unwrap();

        let mut all_selected: HashSet<u32> = HashSet::new();
        for prize in result.results() {
            assert!(
                all_selected.insert(prize.winner.number),
                "winner {} already selected",
                prize.winner.number
            );
            for alt in &prize.alternates {
                assert!(
                    all_selected.insert(alt.number),
                    "alternate {} already selected",
                    alt.number
                );
            }
            assert_eq!(prize.alternates.len(), ALTERNATES_PER_PRIZE as usize);
        }
    }

    #[test]
    fn rejection_sampling_produces_valid_positions() {
        let beacon = test_beacon();
        let hash = [0u8; 32];
        let n: u64 = 100;

        for k in 0..50u32 {
            for counter in 0..50u32 {
                if let Some(pos) = pick_position(&beacon.randomness, &hash, k, counter, n) {
                    assert!(pos < n, "position {pos} out of range for n={n}");
                }
            }
        }
    }

    #[test]
    fn sealed_list_is_immutable() {
        let tickets = make_tickets(5);
        let sealed = seal_list(tickets).unwrap();

        let hash1 = *sealed.hash();
        let hash2 = *sealed.hash();
        assert_eq!(hash1, hash2);
        assert_eq!(sealed.tickets().len(), 5);
        assert!(sealed.sealed_at() > 0);
    }

    #[test]
    fn draw_result_is_immutable() {
        let tickets = make_tickets(10);
        let sealed = seal_list(tickets).unwrap();
        let beacon = test_beacon();

        let result = draw(&sealed, &beacon, 1).unwrap();

        assert_eq!(result.sealed_list_hash(), sealed.hash());
        assert_eq!(result.beacon(), &beacon);
        assert_eq!(result.results().len(), 1);
        assert!(result.drawn_at() > 0);
    }

    #[test]
    fn single_prize_draw() {
        let tickets = make_tickets(10);
        let sealed = seal_list(tickets).unwrap();
        let beacon = test_beacon();

        let result = draw(&sealed, &beacon, 1).unwrap();
        assert_eq!(result.results().len(), 1);
        assert_eq!(result.results()[0].prize_index, 0);
        assert_eq!(result.results()[0].alternates.len(), 2);
    }

    #[test]
    fn maximum_prizes_for_ticket_count() {
        let tickets = make_tickets(3);
        let sealed = seal_list(tickets).unwrap();
        let beacon = test_beacon();

        let result = draw(&sealed, &beacon, 1).unwrap();
        assert_eq!(result.results().len(), 1);

        let tickets2 = make_tickets(3);
        let sealed2 = seal_list(tickets2).unwrap();
        assert!(draw(&sealed2, &beacon, 2).is_err());
    }
}
