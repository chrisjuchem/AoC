#![allow(dead_code)]

use std::borrow::Borrow;
use std::convert::identity;
use std::fmt::{Debug, Display};
use std::ops::{Add, AddAssign, Mul, Neg, Sub};

#[derive(Eq, PartialEq, Copy, Clone, Hash, Debug, Ord, PartialOrd)]
pub struct Loc {
    pub r: i64,
    pub c: i64,
}
impl Loc {
    #[track_caller]
    pub fn new(r: impl TryInto<i64, Error: Debug>, c: impl TryInto<i64, Error: Debug>) -> Self {
        Loc {
            r: r.try_into().unwrap(),
            c: c.try_into().unwrap(),
        }
    }

    pub fn adj(&self) -> [Loc; 4] {
        [
            *self + DeltaLoc::new(1, 0),
            *self + DeltaLoc::new(0, 1),
            *self + DeltaLoc::new(-1, 0),
            *self + DeltaLoc::new(0, -1),
        ]
    }
    pub fn adj8(&self) -> [Loc; 8] {
        [
            *self + DeltaLoc::new(1, 0),
            *self + DeltaLoc::new(1, 1),
            *self + DeltaLoc::new(0, 1),
            *self + DeltaLoc::new(-1, 1),
            *self + DeltaLoc::new(-1, 0),
            *self + DeltaLoc::new(-1, -1),
            *self + DeltaLoc::new(0, -1),
            *self + DeltaLoc::new(1, -1),
        ]
    }
}

/// A - B points from B to A
impl Sub for Loc {
    type Output = DeltaLoc;
    fn sub(self, rhs: Self) -> Self::Output {
        DeltaLoc {
            dr: self.r - rhs.r,
            dc: self.c - rhs.c,
        }
    }
}
impl Add<DeltaLoc> for Loc {
    type Output = Loc;
    fn add(self, rhs: DeltaLoc) -> Self::Output {
        Loc {
            r: self.r + rhs.dr,
            c: self.c + rhs.dc,
        }
    }
}
impl Sub<DeltaLoc> for Loc {
    type Output = Loc;
    fn sub(self, rhs: DeltaLoc) -> Self::Output {
        Loc {
            r: self.r - rhs.dr,
            c: self.c - rhs.dc,
        }
    }
}
impl AddAssign<DeltaLoc> for Loc {
    fn add_assign(&mut self, rhs: DeltaLoc) {
        *self = *self + rhs
    }
}

#[derive(Debug, Eq, PartialEq, Copy, Clone, Hash)]
pub struct DeltaLoc {
    pub dr: i64,
    pub dc: i64,
}
impl DeltaLoc {
    #[track_caller]
    pub fn new(dr: impl TryInto<i64, Error: Debug>, dc: impl TryInto<i64, Error: Debug>) -> Self {
        DeltaLoc {
            dr: dr.try_into().unwrap(),
            dc: dc.try_into().unwrap(),
        }
    }

    pub const fn new_const(dr: i64, dc: i64) -> Self {
        Self { dr, dc }
    }

    pub fn rot_l(self) -> Self {
        Self {
            dr: -self.dc,
            dc: self.dr,
        }
    }
    pub fn rot_r(self) -> Self {
        Self {
            dr: self.dc,
            dc: -self.dr,
        }
    }
}
impl Mul<i64> for DeltaLoc {
    type Output = DeltaLoc;

    fn mul(self, rhs: i64) -> Self::Output {
        Self {
            dr: self.dr * rhs,
            dc: self.dc * rhs,
        }
    }
}
impl Neg for DeltaLoc {
    type Output = Self;

    fn neg(self) -> Self::Output {
        Self {
            dr: -self.dr,
            dc: -self.dc,
        }
    }
}

pub const UP: DeltaLoc = DeltaLoc::new_const(-1, 0);
pub const LEFT: DeltaLoc = DeltaLoc::new_const(0, -1);
pub const DOWN: DeltaLoc = DeltaLoc::new_const(1, 0);
pub const RIGHT: DeltaLoc = DeltaLoc::new_const(0, 1);

pub fn cardinal_dirs() -> impl Iterator<Item = DeltaLoc> {
    [UP, LEFT, DOWN, RIGHT].into_iter()
}
pub fn diagonal_dirs() -> impl Iterator<Item = DeltaLoc> {
    [
        DeltaLoc::new(1, 1),
        DeltaLoc::new(-1, 1),
        DeltaLoc::new(-1, -1),
        DeltaLoc::new(1, -1),
    ]
    .into_iter()
}

// returns min, max
pub fn bounds(i: impl IntoIterator<Item = impl Borrow<Loc>>) -> (Loc, Loc) {
    let (min_r, max_r, min_c, max_c) = i.into_iter().fold(
        (i64::MAX, i64::MIN, i64::MAX, i64::MIN),
        |(min_r, max_r, min_c, max_c), loc| {
            let loc = loc.borrow();
            (
                min_r.min(loc.r),
                max_r.max(loc.r),
                min_c.min(loc.c),
                max_c.max(loc.c),
            )
        },
    );

    (Loc::new(min_r, min_c), Loc::new(max_r, max_c))
}

// pub struct Cell<'g, T> {
//     grid: &'g Grid<T>,
//     loc: Loc,
// }
// impl<'g, T> Deref for Cell<'g, T> {
//     type Target = T;
//     fn deref(&self) -> &T {
//         self.grid.get_ref(self.loc.r, self.loc.c)
//     }
// }
// pub struct CellMut<'g, T> {
//     grid: &'g mut Grid<T>,
//     loc: Loc,
// }
// impl<'g, T> Deref for CellMut<'g, T> {
//     type Target = T;
//     fn deref(&self) -> &T {
//         self.grid.get_ref(self.loc.r, self.loc.c)
//     }
// }
// impl<'g, T> DerefMut for CellMut<'g, T> {
//     fn deref_mut(&mut self) -> &mut T {
//         self.grid.get_mut(self.loc.r, self.loc.c)
//     }
// }

pub struct Grid<T>(Vec<Vec<T>>);
impl<T> Grid<T> {
    pub fn w(&self) -> usize {
        self.0[0].len()
    }
    pub fn h(&self) -> usize {
        self.0.len()
    }

    pub fn cells(&self) -> impl Iterator<Item = ((usize, usize), &T)> {
        self.0
            .iter()
            .enumerate()
            .flat_map(|(r, row)| row.iter().enumerate().map(move |(c, cell)| ((r, c), cell)))
    }

    pub fn cells_mut(&mut self) -> impl Iterator<Item = ((usize, usize), &mut T)> {
        self.0.iter_mut().enumerate().flat_map(|(r, row)| {
            row.iter_mut()
                .enumerate()
                .map(move |(c, cell)| ((r, c), cell))
        })
    }

    pub fn try_get_ref(&self, r: impl TryInto<usize>, c: impl TryInto<usize>) -> Option<&T> {
        let ru = r.try_into().ok()?;
        let cu = c.try_into().ok()?;
        self.0.get(ru).and_then(|row| row.get(cu))
    }
    pub fn try_get_mut(
        &mut self,
        r: impl TryInto<usize>,
        c: impl TryInto<usize>,
    ) -> Option<&mut T> {
        let ru = r.try_into().ok()?;
        let cu = c.try_into().ok()?;
        self.0.get_mut(ru).and_then(|row| row.get_mut(cu))
    }
    #[track_caller]
    pub fn get_ref(
        &self,
        r: impl TryInto<usize, Error: Debug>,
        c: impl TryInto<usize, Error: Debug>,
    ) -> &T {
        let ru = r.try_into().unwrap();
        let cu = c.try_into().unwrap();
        self.0.get(ru).unwrap().get(cu).unwrap()
    }
    #[track_caller]
    pub fn get_mut(
        &mut self,
        r: impl TryInto<usize, Error: Debug>,
        c: impl TryInto<usize, Error: Debug>,
    ) -> &mut T {
        let ru = r.try_into().unwrap();
        let cu = c.try_into().unwrap();
        self.0.get_mut(ru).unwrap().get_mut(cu).unwrap()
    }

    pub fn try_set(&mut self, r: impl TryInto<usize>, c: impl TryInto<usize>, t: T) -> Option<()> {
        let ru = r.try_into().ok()?;
        let cu = c.try_into().ok()?;
        self.0
            .get_mut(ru)
            .and_then(|row| row.get_mut(cu))
            .map(|cell| *cell = t);
        Some(())
    }
    #[track_caller]
    pub fn set(
        &mut self,
        r: impl TryInto<usize, Error: Debug>,
        c: impl TryInto<usize, Error: Debug>,
        t: T,
    ) {
        let ru = r.try_into().unwrap();
        let cu = c.try_into().unwrap();
        *self.0.get_mut(ru).unwrap().get_mut(cu).unwrap() = t;
    }

    pub fn iter(&self) -> GridIter<'_, T, false> {
        GridIter {
            grid: self,
            min_bound: (0, 0),
            max_bound: (self.h(), self.w()),
            next: (0, 0),
            vertical: false,
        }
    }
    pub fn iter_bounds(&self, min: (usize, usize), max: (usize, usize)) -> GridIter<'_, T, false> {
        GridIter {
            grid: self,
            min_bound: min,
            max_bound: max,
            next: min,
            vertical: false,
        }
    }
}
impl<T> Grid<T>
where
    T: PartialEq,
{
    pub fn find(&self, t: &T) -> Option<Loc> {
        for ((r, c), cell) in self.cells() {
            if cell == t {
                return Some(Loc::new(r, c));
            }
        }
        None
    }
}
impl<T: Copy> Grid<T> {
    pub fn try_get(&self, r: impl TryInto<usize>, c: impl TryInto<usize>) -> Option<T> {
        let ru = r.try_into().ok()?;
        let cu = c.try_into().ok()?;
        self.0.get(ru).and_then(|row| row.get(cu)).copied()
    }
    #[track_caller]
    pub fn get(
        &self,
        r: impl TryInto<usize, Error: Debug>,
        c: impl TryInto<usize, Error: Debug>,
    ) -> T {
        let ru = r.try_into().unwrap();
        let cu = c.try_into().unwrap();
        *self.0.get(ru).unwrap().get(cu).unwrap()
    }

    pub fn filled_with(t: T, w: usize, h: usize) -> Self {
        Grid(vec![vec![t; w]; h])
    }
}
impl<T: Clone> Clone for Grid<T> {
    fn clone(&self) -> Self {
        Grid(self.0.clone())
    }
}

impl<T: Display> Grid<T> {
    pub fn print(&self) {
        for r in self.0.iter() {
            for c in r {
                print!("{c}");
            }
            println!();
        }
    }
}

pub fn parse_grid(input: impl AsRef<str>) -> Grid<char> {
    parse_grid_with(input, identity)
}

pub fn parse_grid_with<T>(input: impl AsRef<str>, f: impl Copy + Fn(char) -> T) -> Grid<T> {
    Grid(
        input
            .as_ref()
            .lines()
            .map(|row| row.chars().map(f).collect())
            .collect(),
    )
}

pub struct GridIter<'a, T, const WITH_COORDS: bool> {
    grid: &'a Grid<T>,
    min_bound: (usize, usize),
    max_bound: (usize, usize),
    next: (usize, usize),
    vertical: bool,
}

impl<'a, T, const WITH_COORDS: bool> GridIter<'a, T, WITH_COORDS> {
    // returns
    fn next_impl(&mut self) -> Option<((usize, usize), &'a T)> {
        // exhaustion
        if self.next.0 >= self.max_bound.0 {
            return None;
        }

        let (r, c) = if self.vertical {
            flipped(self.next)
        } else {
            self.next
        };

        let item = self.grid.try_get_ref(r, c)?;
        //increment
        self.next.1 += 1;
        if self.next.1 >= self.max_bound.1 {
            self.next = (self.next.0 + 1, self.min_bound.1);
        }

        Some(((r, c), item))
    }

    pub fn with_coords(self) -> GridIter<'a, T, true> {
        GridIter { ..self }
    }

    pub fn vertical(self) -> Self {
        if self.next != self.min_bound {
            panic!("cannot make GridIter vertical after iteration has started");
        }

        Self {
            vertical: true,
            ..self
        }
    }
}

impl<'a, T> Iterator for GridIter<'a, T, true> {
    type Item = ((usize, usize), &'a T);

    fn next(&mut self) -> Option<Self::Item> {
        self.next_impl()
    }
}

impl<'a, T> Iterator for GridIter<'a, T, false> {
    type Item = &'a T;

    fn next(&mut self) -> Option<Self::Item> {
        self.next_impl().map(|r| r.1)
    }
}

fn flipped<T>(tuple: (T, T)) -> (T, T) {
    (tuple.1, tuple.0)
}

#[cfg(test)]
mod tests {
    use crate::grid::{Grid, parse_grid};

    fn example_grid() -> Grid<char> {
        parse_grid(
            "abcd
efgh
ijkl
mnop",
        )
    }

    #[test]
    fn test_grid_iter() {
        let v: Vec<_> = example_grid().iter().copied().collect();
        assert_eq!(
            v,
            vec![
                'a', 'b', 'c', 'd', 'e', 'f', 'g', 'h', 'i', 'j', 'k', 'l', 'm', 'n', 'o', 'p'
            ]
        );
    }

    #[test]
    fn test_grid_iter_vertical() {
        let v: Vec<_> = example_grid().iter().vertical().copied().collect();
        assert_eq!(
            v,
            vec![
                'a', 'e', 'i', 'm', 'b', 'f', 'j', 'n', 'c', 'g', 'k', 'o', 'd', 'h', 'l', 'p'
            ]
        );
    }

    #[test]
    fn test_grid_iter_bounds() {
        let v: Vec<_> = example_grid()
            .iter_bounds((1, 1), (3, 3))
            .copied()
            .collect();
        assert_eq!(v, vec!['f', 'g', 'j', 'k']);
        let v: Vec<_> = example_grid()
            .iter_bounds((1, 1), (3, 3))
            .vertical()
            .copied()
            .collect();
        assert_eq!(v, vec!['f', 'j', 'g', 'k']);
    }

    #[test]
    fn test_grid_with_coords() {
        let v: Vec<_> = example_grid()
            .iter_bounds((1, 1), (3, 3))
            .vertical()
            .with_coords()
            .map(|(coord, letter)| (coord, *letter))
            .collect();
        assert_eq!(
            v,
            vec![((1, 1), 'f'), ((2, 1), 'j'), ((1, 2), 'g'), ((2, 2), 'k')]
        );
    }
}
