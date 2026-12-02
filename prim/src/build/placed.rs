//! A recipe at its values as placed pieces, for drawing (plan G4): each
//! piece a primitive's tree (`Prim::tree`), mirrored, turned and moved as
//! its part is placed. Nothing is built: a drawing app resolves each
//! piece's booleans per pixel, as it does a primitive's.
//!
//! A primitive's tree is made once for each set of values its parts give
//! it (the hybrid case's 57 placed parts are 17 trees), and every piece
//! placed from it refers to it, so its shapes are meshed and sent once.
//! A part takes only its own pieces (`Leaf::pieces`), as `build_leaves`
//! does; the placed pieces are in `layout`'s order, each part's in its
//! tree's. tests/placed.rs holds them to the solids `build_leaves` makes.
//!
//! As values change, [`Recipe::tree_reusing`] keeps the trees whose
//! primitive and values are as before (a length changed leaves the
//! hinges and corners alone), and makes only the others.

use super::tree::{Place, Tree};
use crate::Error;
use crate::Prim;
use crate::expr::Env;
use crate::recipe::{Recipe, mirror};

/// One piece of a placed part.
#[derive(Debug, Clone, PartialEq)]
pub struct PlacedPiece {
    /// The placement's name (`Hinge/hinge_2F`), as `layout` gives it.
    pub name: String,
    /// The part it is from (`Leaf::path`).
    pub part: String,
    /// The piece's name in its compound, or none for a single solid.
    pub piece: Option<String>,
    /// The part's colour, if the recipe gives one.
    pub colour: Option<[f64; 3]>,
    /// Its tree: an index into [`RecipeTree::trees`].
    pub tree: usize,
    /// Its piece in that tree: an index into [`Tree::pieces`].
    pub index: usize,
    /// Where it goes: mirrored (if the part is), turned, then moved.
    pub place: Place,
}

/// A recipe at its values: the trees its parts are made of, and every
/// piece placed.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct RecipeTree {
    pub trees: Vec<Tree>,
    pub pieces: Vec<PlacedPiece>,
    /// What each tree is made from: its primitive, at its values.
    pub made_from: Vec<(Prim, Vec<(String, String)>)>,
}

impl RecipeTree {
    /// No trees: nothing to take from (a `static`'s start).
    pub const EMPTY: RecipeTree = RecipeTree { trees: Vec::new(), pieces: Vec::new(), made_from: Vec::new() };
}

impl Recipe {
    /// The recipe at `env` (from `names`) for drawing: each placed part's
    /// pieces, as trees left for the drawing to resolve.
    pub fn tree(&self, env: &Env) -> Result<RecipeTree, Error> {
        self.tree_reusing(env, &RecipeTree::default()).map(|(t, _)| t)
    }

    /// As [`Recipe::tree`], taking from `last` each tree made from the same
    /// primitive at the same values; with, for each tree, the one of
    /// `last`'s it is (none: made now).
    pub fn tree_reusing(&self, env: &Env, last: &RecipeTree) -> Result<(RecipeTree, Vec<Option<usize>>), Error> {
        let layout = self.layout(env)?;
        let leaves = self.leaves(env)?;
        // The parts placed, and the distinct trees they need.
        let mut builds: Vec<(usize, Vec<(String, String)>)> = vec![];
        let mut uses: Vec<(usize, usize)> = vec![];
        for p in &layout {
            let i =
                leaves.iter().position(|l| l.path == p.part).ok_or_else(|| Error(format!("no part {:?}", p.part)))?;
            let leaf = &leaves[i];
            let same =
                |b: &(usize, Vec<(String, String)>)| std::ptr::eq(leaves[b.0].prim, leaf.prim) && b.1 == leaf.values;
            let b = builds.iter().position(same).unwrap_or_else(|| {
                builds.push((i, leaf.values.clone()));
                builds.len() - 1
            });
            uses.push((i, b));
        }
        let kept: Vec<Option<usize>> = builds
            .iter()
            .map(|(i, values)| last.made_from.iter().position(|(p, v)| p == leaves[*i].prim && v == values))
            .collect();
        let missing: Vec<&(usize, Vec<(String, String)>)> =
            builds.iter().zip(&kept).filter(|(_, k)| k.is_none()).map(|(b, _)| b).collect();
        let mut made = crate::par::map(&missing, |(i, values)| {
            let prim = leaves[*i].prim;
            prim.names(values).and_then(|env| prim.tree(&env))
        })
        .into_iter();
        let mut out = RecipeTree::default();
        for ((i, values), k) in builds.iter().zip(&kept) {
            let tree = match k {
                Some(k) => last.trees[*k].clone(),
                None => made.next().expect("one made for each missing")?,
            };
            out.trees.push(tree);
            out.made_from.push((leaves[*i].prim.clone(), values.clone()));
        }
        for (p, (i, b)) in layout.iter().zip(uses) {
            let leaf = &leaves[i];
            let at = |e: &str| Error(format!("part {}: {e}", leaf.path));
            let tree = &out.trees[b];
            let chosen: Vec<usize> = match leaf.pieces {
                None => (0..tree.pieces.len()).collect(),
                Some(take) => {
                    let found: Vec<usize> = (0..tree.pieces.len())
                        .filter(|&k| tree.pieces[k].name.as_ref().is_some_and(|n| take.contains(n)))
                        .collect();
                    if found.len() != take.len() {
                        return Err(at(&format!("pieces {take:?}, not all in its compound")));
                    }
                    found
                }
            };
            let placed = Place { m: p.rotation, t: p.at };
            let place = match leaf.mirror {
                Some(axis) => Place::linear(mirror(axis)).then(&placed),
                None => placed,
            };
            for k in chosen {
                out.pieces.push(PlacedPiece {
                    name: p.name.clone(),
                    part: leaf.path.clone(),
                    piece: tree.pieces[k].name.clone(),
                    colour: leaf.colour,
                    tree: b,
                    index: k,
                    place,
                });
            }
        }
        Ok((out, kept))
    }
}
