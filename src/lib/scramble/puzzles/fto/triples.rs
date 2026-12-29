use cubing::kpuzzle::{KPattern, KPuzzle};
use crate::_internal::search::coordinates::graph_enumerated_derived_pattern_puzzle::{DerivedPatternIndex, GraphEnumeratedDerivedPatternPuzzle};
use crate::_internal::search::coordinates::pattern_deriver::{DerivedPuzzle, PatternDeriver};
use crate::_internal::search::iterative_deepening::iterative_deepening_search::IterativeDeepeningSearch;
use crate::experimental_lib_api::CompoundDerivedPuzzle;
use crate::scramble::puzzles::fto::phase2::FTOPhase2PatternDeriver;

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



type Phase2Triples2xPuzzle = CompoundDerivedPuzzle<KPuzzle, Phase2Triples1xPuzzle, Phase2Triples1xPuzzle>;
type Phase2Triples4xPuzzle = CompoundDerivedPuzzle<KPuzzle, Phase2Triples2xPuzzle, Phase2Triples2xPuzzle>;

pub struct FTOPhase2Search {
    search: IterativeDeepeningSearch<Phase2Triples4xPuzzle>
}

#[cfg(test)]
mod tests {
    use crate::scramble::puzzles::definitions::fto_phase2_triple_color_kpuzzle;

    #[test]
    fn test(){
        let triple_kpuzzle = fto_phase2_triple_color_kpuzzle();
        
    }

}