use std::collections::{VecDeque};
use cityhasher::HashSet;
use cubing::alg::parse_alg;
use cubing::kpuzzle::{KPattern, KPuzzle};
use crate::_internal::search::coordinates::graph_enumerated_derived_pattern_puzzle::{DerivedPatternIndex, GraphEnumeratedDerivedPatternPuzzle};
use crate::_internal::search::coordinates::pattern_deriver::{DerivedPuzzle, PatternDeriver};
use crate::_internal::search::iterative_deepening::iterative_deepening_search::{ImmutableSearchData, IterativeDeepeningSearch};
use crate::experimental_lib_api::{CompoundDerivedPuzzle};
use crate::scramble::puzzles::definitions::fto_kpuzzle;
use crate::scramble::scramble_search::move_list_from_vec;

#[derive(Clone, Debug)]
pub(crate) struct FTOPhase2TriplesPatternDeriver {}

impl PatternDeriver for FTOPhase2TriplesPatternDeriver{
    type DerivedPattern = KPattern;

    fn derive_pattern(&self, source_puzzle_pattern: &KPattern) -> Option<Self::DerivedPattern> {
        todo!()
    }
}

type Phase2Triples1xPuzzle = GraphEnumeratedDerivedPatternPuzzle<KPuzzle, FTOPhase2TriplesPatternDeriver>;
impl PatternDeriver for Phase2Triples1xPuzzle{
    type DerivedPattern = DerivedPatternIndex<Phase2Triples1xPuzzle>;

    fn derive_pattern(&self, source_puzzle_pattern: &KPattern) -> Option<Self::DerivedPattern> {
        match self.full_pattern_to_derived_pattern(source_puzzle_pattern) {
            Ok(derived_pattern) => { Some(derived_pattern) }
            Err(_) => { None }
        }
    }
}

impl DerivedPuzzle<KPuzzle> for Phase2Triples1xPuzzle{

}

impl Phase2Triples1xPuzzle{
    fn default_pattern_for_triple_color(index : u32) -> KPattern{
        let alg = match index{
            0 => {parse_alg!("")},
            1 => {parse_alg!("L' R' L D L")},
            2 => {parse_alg!("R' B' R D R")},
            3 => {parse_alg!("B' L' B D B")},
            _ => {panic!()}
        };

        let kpuzzle = fto_kpuzzle();
        let kpattern = kpuzzle.default_pattern().apply_alg(alg).unwrap();

        kpattern
    }
}

type Phase2Triples2xPuzzle = CompoundDerivedPuzzle<KPuzzle, Phase2Triples1xPuzzle, Phase2Triples1xPuzzle>;
type Phase2Triples4xPuzzle = CompoundDerivedPuzzle<KPuzzle, Phase2Triples2xPuzzle, Phase2Triples2xPuzzle>;

pub struct FTOPhase2Search {
    search: IterativeDeepeningSearch<Phase2Triples4xPuzzle>
}

fn generate_triples_starting_patterns() -> Vec<KPattern>{
    let kpuzzle = fto_kpuzzle();

    let mut queue  : VecDeque::<KPattern> = VecDeque::from([kpuzzle.default_pattern()]);

    let mut visited = HashSet::<KPattern>::default();

    while let Some(representative_pattern) = queue.pop_front() {
        todo!()
    }

    visited.into_iter().collect()
}



pub fn fto_phase2_triples_search() -> FTOPhase2Search{

    let kpuzzle = fto_kpuzzle();
    let pattern_deriver = FTOPhase2TriplesPatternDeriver{};
    let starting_patterns = generate_triples_starting_patterns();
    let generator_moves = move_list_from_vec(vec!["R", "L", "B", "U", "D"]);

    let triple1x_kpuzzle = Phase2Triples1xPuzzle::new(kpuzzle.clone(), pattern_deriver, starting_patterns, generator_moves);

    let search = IterativeDeepeningSearch{
        immutable_search_data: ImmutableSearchData::try_from_common_options_with_auto_search_generators(

        ),
        stored_search_adaptations: StoredSearchAdaptations {},
        prune_table: Box::new(()),
    };

    FTOPhase2Search{
        search
    }
}

#[cfg(test)]
mod tests {
    use crate::scramble::puzzles::definitions::fto_phase2_triple_color_kpuzzle;

    #[test]
    fn test(){
        let triple_kpuzzle = fto_phase2_triple_color_kpuzzle();
        
    }

}