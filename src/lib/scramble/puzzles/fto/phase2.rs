use cubing::alg::Alg;
use cubing::kpuzzle::{KPattern, KPuzzle};
use crate::_internal::errors::SearchError;
use crate::_internal::search::coordinates::graph_enumerated_derived_pattern_puzzle::GraphEnumeratedDerivedPatternPuzzle;
use crate::_internal::search::coordinates::pattern_deriver::{PatternDeriver};
use crate::_internal::search::iterative_deepening::iterative_deepening_search::{IterativeDeepeningSearch};
use crate::experimental_lib_api::{SearchPhase};

#[derive(Clone, Debug)]
pub(crate) struct FTOPhase2PatternDeriver {}

impl PatternDeriver<KPuzzle> for FTOPhase2PatternDeriver {
    type DerivedPattern = KPattern;

    fn derive_pattern(&self, source_puzzle_pattern: &KPattern) -> Option<Self::DerivedPattern> {
        None
    }
}

type FTOPhase2EdgesPuzzle = GraphEnumeratedDerivedPatternPuzzle<KPuzzle, FTOPhase2PatternDeriver>;

impl PatternDeriver<KPuzzle> for FTOPhase2EdgesPuzzle{
    type DerivedPattern = KPattern;

    fn derive_pattern(&self, source_puzzle_pattern: &KPattern) -> Option<Self::DerivedPattern> {
        None
    }
}

pub struct FTOPhase2Search {
    search: IterativeDeepeningSearch
}

impl Default for FTOPhase2Search{
    fn default() -> Self {
        todo!()
    }
}

impl SearchPhase<KPuzzle> for FTOPhase2Search{
    fn phase_name(&self) -> &str {
        "Solve R, L, B centers+edges, solve all triples"
    }

    fn solutions<'a>(&'a mut self, phase_search_pattern: &KPattern) -> Result<Box<dyn Iterator<Item=Alg> + 'a>, SearchError> {

        todo!();
    }
}

pub fn phase2_search_phase() -> FTOPhase2Search{
    FTOPhase2Search::default()
}


