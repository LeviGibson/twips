use std::process::exit;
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
        let kpuzzle = fto_phase2_edges_kpuzzle();
        let mut pattern = kpuzzle.default_pattern();
        let edges_map = [0, -1, 1, -1, 2, -1, 3, 4, 5, 6, 7, 8];

        let fto_edges_orbit = &fto_kpuzzle().data.ordered_orbit_info[2];
        let fto_phase2_edges_orbit = &fto_phase2_edges_kpuzzle().data.ordered_orbit_info[0];

        for i in 0..12{
            if edges_map[i] != -1{
                let edge_value = edges_map[source_puzzle_pattern.get_piece(fto_edges_orbit, i as u8) as usize];
                pattern.set_piece(fto_phase2_edges_orbit, edges_map[i] as u8,
                                  edge_value as u8)
            }
        }

        Some(pattern)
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

#[cfg(test)]
mod tests {
    use crate::_internal::search::coordinates::pattern_deriver::PatternDeriver;
    use crate::scramble::puzzles::definitions::{fto_kpuzzle, fto_phase2_edges_kpuzzle};
    use crate::scramble::puzzles::fto::phase2::FTOPhase2PatternDeriver;

    #[test]
    fn test() {
        let deriver = FTOPhase2PatternDeriver{};
        let pattern = deriver.derive_pattern(&fto_kpuzzle().default_pattern()).unwrap();
        assert_eq!(pattern, fto_phase2_edges_kpuzzle().default_pattern());
    }

}


