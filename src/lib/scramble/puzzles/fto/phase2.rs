use std::process::exit;
use cubing::alg::{parse_move, Alg};
use cubing::kpuzzle::{KPattern, KPuzzle};
use crate::_internal::errors::SearchError;
use crate::_internal::search::blank_prune_table::BlankPruneTable;
use crate::_internal::search::coordinates::graph_enumerated_derived_pattern_puzzle::GraphEnumeratedDerivedPatternPuzzle;
use crate::_internal::search::coordinates::graph_enumerated_derived_pattern_puzzle_prune_table::GraphEnumeratedDerivedPatternPuzzlePruneTable;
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
    <GraphEnumeratedDerivedPatternPuzzle<KPuzzle, FTOPhase2PatternDeriver>>
}

impl Default for FTOPhase2Search{
    fn default() -> Self {
        let kpuzzle = fto_kpuzzle();
        let derived_kpuzzle = fto_phase2_edges_kpuzzle();

        let generator = move_list_from_vec(vec!["R", "L", "B", "U"]);

        let pattern_deriver = FTOPhase2PatternDeriver{};

        let mut phase2_target_patterns = vec![];
        for r in 0..3{
            for l in 0..3{
                for b in 0..3{
                    let mut solved_kpattern = kpuzzle.default_pattern();

                    for _ in 0..r{solved_kpattern = solved_kpattern.apply_move(parse_move!("R")).unwrap();}
                    for _ in 0..l{solved_kpattern = solved_kpattern.apply_move(parse_move!("L")).unwrap();}
                    for _ in 0..b{solved_kpattern = solved_kpattern.apply_move(parse_move!("B")).unwrap();}

                    phase2_target_patterns.push(solved_kpattern);
                }
            }
        }

        let graph_enumerated_derived_puzzle = FTOPhase2EdgesPuzzle::new(kpuzzle.clone(), pattern_deriver, phase2_target_patterns.clone(), generator.clone());

        let phase2_target_derived_pattern_indices = phase2_target_patterns.iter().map(
            |pattern| {
                graph_enumerated_derived_puzzle.full_pattern_to_derived_pattern(pattern).unwrap()
            }
        ).collect();

        let prune_table = GraphEnumeratedDerivedPatternPuzzlePruneTable::new(graph_enumerated_derived_puzzle.clone());

        let search = IterativeDeepeningSearch::new(
            ImmutableSearchData::try_from_common_options_with_auto_search_generators(
                graph_enumerated_derived_puzzle,
                generator,
                phase2_target_derived_pattern_indices,
                Default::default(),
            )
                .unwrap(),
            StoredSearchAdaptations::default(),
            Box::new(prune_table),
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
        let derived_index = self.search.immutable_search_data.tpuzzle.full_pattern_to_derived_pattern(phase_search_pattern);
        Ok(Box::new(self.search.search(&derived_index.unwrap(), Default::default(), Default::default())))
    }
}

pub fn phase2_search_phase() -> FTOPhase2Search{
    FTOPhase2Search::default()
}

#[cfg(test)]
mod tests {
    use cubing::alg::parse_alg;
    use crate::_internal::search::coordinates::pattern_deriver::PatternDeriver;
    use crate::experimental_lib_api::SearchPhase;
    use crate::scramble::puzzles::definitions::{fto_kpuzzle, fto_phase2_edges_kpuzzle};
    use crate::scramble::puzzles::fto::phase2::{phase2_search_phase, FTOPhase2PatternDeriver};

    #[test]
    fn test() {
        let deriver = FTOPhase2PatternDeriver{};
        let pattern = deriver.derive_pattern(&fto_kpuzzle().default_pattern()).unwrap();
        assert_eq!(pattern, fto_phase2_edges_kpuzzle().default_pattern());
    }

    #[test]
    fn test_1_move_from_solved(){
        let mut searchphase = phase2_search_phase();
        let kpuzzle = fto_kpuzzle();
        let mut kpattern = kpuzzle.default_pattern().apply_alg(parse_alg!("R L D B U R L D B R' L' U' R' U' L U R B R U L")).unwrap();

        let mut solutions_iterator = searchphase.solutions(&kpattern).unwrap();
        let solution = solutions_iterator.next().unwrap();

        let hopefully_solved_kpattern = kpattern.apply_alg(&solution).unwrap();
        
    }

}


