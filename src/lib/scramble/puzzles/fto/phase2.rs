use cubing::alg::{parse_move, Alg};
use cubing::kpuzzle::{KPattern, KPuzzle};
use crate::_internal::errors::SearchError;
use crate::_internal::search::blank_prune_table::BlankPruneTable;
use crate::_internal::search::coordinates::graph_enumerated_derived_pattern_puzzle::GraphEnumeratedDerivedPatternPuzzle;
use crate::_internal::search::coordinates::pattern_deriver::{PatternDeriver};
use crate::_internal::search::iterative_deepening::iterative_deepening_search::{ImmutableSearchData, IterativeDeepeningSearch};
use crate::_internal::search::iterative_deepening::search_adaptations::StoredSearchAdaptations;
use crate::experimental_lib_api::{SearchPhase};
use crate::scramble::puzzles::definitions::{fto_kpuzzle, fto_phase2_edges_kpuzzle};
use crate::scramble::scramble_search::move_list_from_vec;

#[derive(Clone, Debug)]
pub(crate) struct FTOPhase2PatternDeriver {}

impl PatternDeriver<KPuzzle> for FTOPhase2PatternDeriver {
    type DerivedPattern = KPattern;

    fn derive_pattern(&self, source_puzzle_pattern: &KPattern) -> Option<Self::DerivedPattern> {
        None
    }
}

type FTOPhase2EdgesPuzzle = GraphEnumeratedDerivedPatternPuzzle<KPuzzle, FTOPhase2PatternDeriver>;

pub struct FTOPhase2Search {
    search: IterativeDeepeningSearch
}

impl Default for FTOPhase2Search{
    fn default() -> Self {
        let kpuzzle = fto_kpuzzle();
        let derived_kpuzzle = fto_phase2_edges_kpuzzle();

        let generator = move_list_from_vec(vec!["R", "L", "B", "U", "D"]);


        let mut phase2_target_patterns = vec![];
        for r in 0..3{
            for l in 0..3{
                for b in 0..3{
                    let mut solved_kpattern = derived_kpuzzle.default_pattern();

                    for _ in 0..r{solved_kpattern = solved_kpattern.apply_move(parse_move!("R")).unwrap();}
                    for _ in 0..l{solved_kpattern = solved_kpattern.apply_move(parse_move!("L")).unwrap();}
                    for _ in 0..b{solved_kpattern = solved_kpattern.apply_move(parse_move!("B")).unwrap();}

                    phase2_target_patterns.push(solved_kpattern);
                }
            }
        }

        // TODO: support swapping out the full calculation of whether a pattern is solved?
        let search = IterativeDeepeningSearch::new(
            ImmutableSearchData::try_from_common_options_with_auto_search_generators(
                kpuzzle.clone(),
                generator,
                phase2_target_patterns,
                Default::default(),
            )
                .unwrap(),
            StoredSearchAdaptations::default(),
            Box::new(BlankPruneTable {}),
        );
        Self {
            search,
        }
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


