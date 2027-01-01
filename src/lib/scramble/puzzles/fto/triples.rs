use std::collections::{VecDeque, HashSet};
use cubing::alg::{parse_alg, Move};
use cubing::kpuzzle::{KPattern, KPuzzle};
use crate::_internal::search::coordinates::graph_enumerated_derived_pattern_puzzle::{DerivedPatternIndex, GraphEnumeratedDerivedPatternPuzzle};
use crate::_internal::search::coordinates::pattern_deriver::{DerivedPuzzle, PatternDeriver};
use crate::_internal::search::iterative_deepening::iterative_deepening_search::{ImmutableSearchData, IterativeDeepeningSearch};
use crate::_internal::search::mask_pattern::apply_mask;
use crate::experimental_lib_api::{CompoundDerivedPuzzle};
use crate::scramble::puzzles::definitions::{fto_kpuzzle, fto_phase2_bl_triples_kpattern, fto_phase2_br_triples_kpattern, fto_phase2_f_triples_kpattern, fto_phase2_u_triples_kpattern};
use crate::scramble::scramble_search::move_list_from_vec;

#[derive(Clone, Debug)]
enum TripleFace{U, F, BR, BL }

#[derive(Clone, Debug)]
struct FTOPhase2Triples1xPatternDeriver{
    face : TripleFace
}

impl FTOPhase2Triples1xPatternDeriver{
    fn new(face : TripleFace) -> Self{
        Self{face}
    }
}

impl PatternDeriver for FTOPhase2Triples1xPatternDeriver{
    type DerivedPattern = KPattern;

    fn derive_pattern(&self, source_puzzle_pattern: &KPattern) -> Option<Self::DerivedPattern> {
        let mask = match self.face{
            TripleFace::U => {fto_phase2_u_triples_kpattern()}
            TripleFace::F => {fto_phase2_f_triples_kpattern()}
            TripleFace::BR => {fto_phase2_br_triples_kpattern()}
            TripleFace::BL => {fto_phase2_bl_triples_kpattern()}
        };

        let masked_kpattern = apply_mask(source_puzzle_pattern, mask).unwrap();

        Some(masked_kpattern)
    }
}

type FTOPhase2Triples1xPuzzle = GraphEnumeratedDerivedPatternPuzzle<KPuzzle, FTOPhase2Triples1xPatternDeriver>;

fn graph_enumerate_solved_triples() -> Vec<KPattern>{
    let kpuzzle = fto_kpuzzle();
    let default_pattern = kpuzzle.default_pattern();
    let pattern_deriver = FTOPhase2Triples1xPatternDeriver::new(TripleFace::U); // U is an arbitrary choice.

    let mut visited_derived_kpatterns: HashSet<KPattern> = HashSet::new();
    let mut solved_kpatterns: Vec<KPattern> = Vec::new();
    let mut fringe: VecDeque<KPattern> = VecDeque::from([default_pattern]);

    let generator = move_list_from_vec(vec!["R", "L", "D", "B"]);

    while let Some(representative_pattern) = fringe.pop_front(){
        let Some(lookup_pattern) = pattern_deriver.derive_pattern(&representative_pattern)
        else {
            panic!();
        };

        if visited_derived_kpatterns.contains(&lookup_pattern){continue;}

        solved_kpatterns.push(representative_pattern.clone());
        visited_derived_kpatterns.insert(lookup_pattern.clone());

        for move_info in generator.iter(){
            let transformed_kpattern = representative_pattern.apply_move(move_info).unwrap();
            fringe.push_back(transformed_kpattern);
        }
    }

    solved_kpatterns
}

impl FTOPhase2Triples1xPuzzle{
    fn new_with_pattern_deriver(face : TripleFace) -> Self{
        let kpuzzle = fto_kpuzzle();
        let pattern_deriver = FTOPhase2Triples1xPatternDeriver::new(face);

        let generator_moves = move_list_from_vec(vec!["R", "L", "U", "D", "B"]);

        let derived_puzzle = GraphEnumeratedDerivedPatternPuzzle::new(
            kpuzzle.clone(),
            pattern_deriver,
            graph_enumerate_solved_triples(),
            generator_moves
        );

        derived_puzzle
    }
}

pub fn fto_triples_phase2_search(){

}

#[cfg(test)]
mod tests {
    use cubing::alg::parse_alg;
    use crate::_internal::search::coordinates::pattern_deriver::PatternDeriver;
    use crate::scramble::puzzles::definitions::{fto_kpuzzle, fto_phase2_u_triples_kpattern};
    use crate::scramble::puzzles::fto::triples::{graph_enumerate_solved_triples, FTOPhase2Triples1xPatternDeriver, FTOPhase2Triples1xPuzzle, TripleFace};

    #[test]
    fn test_fto_phase2_solved_triples_bfs(){
        let solved_triples = graph_enumerate_solved_triples();
        assert_eq!(solved_triples.len(), 160); // 161 is the number gotten from tnoodle-lib
    }

    #[test]
    fn test(){
        let kpuzzle = FTOPhase2Triples1xPuzzle::new_with_pattern_deriver(TripleFace::U);

    }

    #[test]
    fn test_mask(){
        let solved_kpattern = fto_kpuzzle().default_pattern();

        let deriver_u = FTOPhase2Triples1xPatternDeriver::new(TripleFace::U);
        let deriver_f = FTOPhase2Triples1xPatternDeriver::new(TripleFace::F);
        let deriver_br = FTOPhase2Triples1xPatternDeriver::new(TripleFace::BR);
        let deriver_bl = FTOPhase2Triples1xPatternDeriver::new(TripleFace::BL);

        assert_eq!(
            deriver_u.derive_pattern(&solved_kpattern.apply_alg(parse_alg!("L' R' L D L")).unwrap()),
            deriver_f.derive_pattern(&solved_kpattern.clone())
        );

        assert_eq!(
            deriver_u.derive_pattern(&solved_kpattern.apply_alg(parse_alg!("R' B' R D R")).unwrap()),
            deriver_br.derive_pattern(&solved_kpattern.clone())
        );

        assert_eq!(
            deriver_u.derive_pattern(&solved_kpattern.apply_alg(parse_alg!("B' L' B D B")).unwrap()),
            deriver_bl.derive_pattern(&solved_kpattern.clone())
        );

    }

    #[test]
    fn generate_masks(){
        let default_kpattern = fto_phase2_u_triples_kpattern();
        let u = default_kpattern.apply_alg(parse_alg!("")).unwrap();
        let f = default_kpattern.apply_alg(parse_alg!("L' R' L D L")).unwrap();
        let br = default_kpattern.apply_alg(parse_alg!("R' B' R D R")).unwrap();
        let bl = default_kpattern.apply_alg(parse_alg!("B' L' B D B")).unwrap();

        println!("{}", serde_json::to_string_pretty(&bl.to_data()).unwrap());
    }

}