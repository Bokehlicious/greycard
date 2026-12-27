//! The best of a burst picked by pairs: the best so far stands on the
//! left, the next frame comes in beside it, one of the two is kept and
//! the other is out, until one is left.
//!
//! Only what is decided is here. The round changes no frame: the
//! window reads the pair to show, and what the winner gets once
//! [`Round::winner`] names it. Frames are named by `F`, which must
//! hold while the list changes under the round (a frame's key, not its
//! row or its cell).

use std::collections::VecDeque;

/// Which of the two is kept.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Keep {
    /// The best so far, on the left.
    Best,
    /// The frame beside it, which is then the best so far.
    Other,
}

/// One choice: the pair as it stood, and which of them was kept.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Choice<F> {
    best: F,
    beside: F,
    kept: Keep,
}

impl<F: PartialEq> Choice<F> {
    fn winner(&self) -> &F {
        match self.kept {
            Keep::Best => &self.best,
            Keep::Other => &self.beside,
        }
    }

    fn holds(&self, frame: &F) -> bool {
        self.best == *frame || self.beside == *frame
    }

    fn into_loser(self) -> F {
        match self.kept {
            Keep::Best => self.beside,
            Keep::Other => self.best,
        }
    }
}

/// A round over some frames. Each is either still in, or out by the
/// one choice that names it the loser.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Round<F> {
    /// The frames still in: the best so far, the one beside it, then
    /// those waiting, in the order they come in.
    left: VecDeque<F>,
    /// The choices made, the latest last.
    choices: Vec<Choice<F>>,
}

impl<F: Clone + PartialEq> Round<F> {
    /// A round over `frames` in their order, each once. None with fewer
    /// than two, which leave nothing to choose.
    pub fn new(frames: impl IntoIterator<Item = F>) -> Option<Self> {
        let mut left = VecDeque::new();
        for frame in frames {
            if !left.contains(&frame) {
                left.push_back(frame);
            }
        }
        (left.len() > 1).then_some(Self {
            left,
            choices: Vec::new(),
        })
    }

    /// The two to show: the best so far, and the frame beside it. None
    /// once the round is over.
    pub fn pair(&self) -> Option<(&F, &F)> {
        Some((self.left.front()?, self.left.get(1)?))
    }

    /// The frame that comes in after the next choice, whichever way it
    /// goes, to be decoded ahead of it.
    pub fn next(&self) -> Option<&F> {
        self.left.get(2)
    }

    /// How many frames are still in, the two shown among them.
    pub fn left(&self) -> usize {
        self.left.len()
    }

    /// One of the pair kept, the other out, and the next frame in
    /// beside the one kept. False, and nothing done, once the round is
    /// over.
    pub fn choose(&mut self, kept: Keep) -> bool {
        let Some((best, beside)) = self.pair() else {
            return false;
        };
        self.choices.push(Choice {
            best: best.clone(),
            beside: beside.clone(),
            kept,
        });
        self.left.remove(match kept {
            Keep::Best => 1,
            Keep::Other => 0,
        });
        true
    }

    /// The last choice taken back: its pair stands again as it stood,
    /// and the frame that had come in waits first in line. False with
    /// no choice to take back.
    pub fn take_back(&mut self) -> bool {
        let Some(last) = self.choices.pop() else {
            return false;
        };
        self.left.retain(|f| !last.holds(f));
        self.left.push_front(last.beside);
        self.left.push_front(last.best);
        true
    }

    /// `frame` is gone from the list (deleted, moved, or hidden by a
    /// filter), so it is out of the round with every choice it was in.
    /// The frames it had put out are in again, last in line: nothing
    /// that is still here was found better than them. True when the
    /// round held it.
    pub fn leave(&mut self, frame: &F) -> bool {
        let held = self.left.contains(frame) || self.choices.iter().any(|c| c.holds(frame));
        self.left.retain(|f| f != frame);
        let (with, without) = std::mem::take(&mut self.choices)
            .into_iter()
            .partition(|c: &Choice<F>| c.holds(frame));
        self.choices = without;
        for choice in with {
            if choice.winner() == frame {
                self.left.push_back(choice.into_loser());
            }
        }
        held
    }

    /// Whether there is nothing more to choose.
    pub fn is_over(&self) -> bool {
        self.left.len() < 2
    }

    /// The frame the round was for: the last one in, once it is over.
    /// None for a frame only left because the others went away, which
    /// was never chosen over any.
    pub fn winner(&self) -> Option<&F> {
        let last = self.left.front().filter(|_| self.is_over())?;
        self.choices
            .iter()
            .any(|c| c.winner() == last)
            .then_some(last)
    }
}

#[cfg(test)]
mod tests {
    use super::Keep::{Best, Other};
    use super::*;

    fn round(frames: &str) -> Round<char> {
        Round::new(frames.chars()).unwrap()
    }

    /// The best so far stays on the left while the others come in one
    /// by one, and one put in its place stays there in turn.
    #[test]
    fn the_better_of_each_pair_stays_until_one_is_left() {
        let mut r = round("abcd");
        assert_eq!(
            (r.pair(), r.next(), r.left()),
            (Some((&'a', &'b')), Some(&'c'), 4)
        );
        assert!(r.choose(Best));
        assert_eq!(
            (r.pair(), r.next(), r.left()),
            (Some((&'a', &'c')), Some(&'d'), 3)
        );
        assert!(r.choose(Other));
        assert_eq!(
            (r.pair(), r.next(), r.left()),
            (Some((&'c', &'d')), None, 2)
        );
        assert_eq!((r.is_over(), r.winner()), (false, None));
        assert!(r.choose(Best));
        assert_eq!((r.pair(), r.left()), (None, 1));
        assert_eq!((r.is_over(), r.winner()), (true, Some(&'c')));
        assert!(!r.choose(Other), "a choice with one frame left");
        assert_eq!(r.winner(), Some(&'c'));
    }

    #[test]
    fn a_round_takes_two_frames_or_more_each_once() {
        assert_eq!(Round::<char>::new([]), None);
        assert_eq!(Round::new(['a']), None);
        assert_eq!(Round::new(['a', 'a']), None);
        assert_eq!(round("aba"), round("ab"));
    }

    /// Whatever is chosen, a round of `n` frames takes `n - 1` choices,
    /// its winner is the one the choices say, and taking every choice
    /// back passes through the same rounds to the first.
    #[test]
    fn every_way_through_a_round_ends_and_can_be_walked_back() {
        for way in 0..1u32 << 5 {
            let mut r = round("abcdef");
            let mut best = 'a';
            let mut were = Vec::new();
            for (k, comes_in) in "bcdef".chars().enumerate() {
                assert_eq!(r.pair(), Some((&best, &comes_in)));
                were.push(r.clone());
                let kept = if way >> k & 1 == 0 { Best } else { Other };
                assert!(r.choose(kept));
                if kept == Other {
                    best = comes_in;
                }
            }
            assert_eq!(r.winner(), Some(&best), "way {way:05b}");
            while let Some(was) = were.pop() {
                assert!(r.take_back());
                assert_eq!(r, was, "way {way:05b}");
            }
            assert!(!r.take_back(), "nothing left to take back");
        }
    }

    /// One waiting, or already out, goes without a word; one on screen
    /// makes room for the next.
    #[test]
    fn a_frame_gone_from_the_list_leaves_the_round() {
        let mut r = round("abcd");
        r.choose(Best);
        assert!(r.leave(&'d'), "waiting");
        assert_eq!(r.pair(), Some((&'a', &'c')));
        assert!(r.leave(&'b'), "already out");
        assert_eq!((r.pair(), r.left()), (Some((&'a', &'c')), 2));
        assert!(!r.take_back(), "its choice went with it");
        assert!(!r.leave(&'x'), "never in it");

        let mut r = round("abc");
        assert!(r.leave(&'b'), "beside the best");
        assert_eq!(r.pair(), Some((&'a', &'c')));
    }

    /// The best so far gone brings back those it put out, not those put
    /// out by one that is still there or came back.
    #[test]
    fn the_best_gone_brings_back_the_frames_it_put_out() {
        let mut r = round("abcde");
        r.choose(Other); // b over a
        r.choose(Other); // c over b
        r.choose(Best); // c over d
        assert!(r.leave(&'c'));
        assert_eq!(
            (r.pair(), r.next(), r.left()),
            (Some((&'e', &'b')), Some(&'d'), 3)
        );
        // a is still out, by b.
        r.choose(Other);
        r.choose(Best);
        assert_eq!(r.winner(), Some(&'b'));
        // The choices from before it went can still be taken back.
        assert!(r.take_back() && r.take_back() && r.take_back());
        assert_eq!(r.pair(), Some((&'a', &'b')));
        assert_eq!(r.left(), 4);
        assert!(!r.take_back());
    }

    /// A frame only left over was chosen over none, so it wins nothing.
    #[test]
    fn a_frame_left_alone_is_no_winner() {
        let mut r = round("ab");
        r.leave(&'b');
        assert_eq!((r.is_over(), r.winner()), (true, None));
        r.leave(&'a');
        assert_eq!((r.is_over(), r.winner(), r.left()), (true, None, 0));

        let mut r = round("ab");
        r.choose(Best);
        r.leave(&'a');
        assert_eq!((r.left(), r.winner()), (1, None), "b, back in, beat none");

        let mut r = round("abc");
        r.choose(Best);
        r.leave(&'c');
        assert_eq!(r.winner(), Some(&'a'), "chosen over b");
    }
}
