use cubing::alg::parse_alg;
use cubing::kpuzzle::{KPattern, KPuzzle};
use crate::_internal::puzzle_traits::puzzle_traits::HashablePatternPuzzle;
use crate::_internal::search::coordinates::pattern_deriver::{DerivedPuzzle, PatternDeriver};
use crate::_internal::search::coordinates::unenumerated_derived_pattern_puzzle::UnenumeratedDerivedPatternPuzzle;
use crate::_internal::search::hash_prune_table::{HashPruneTable, HashPruneTableSizeBounds};
use crate::_internal::search::iterative_deepening::individual_search::IndividualSearchOptions;
use crate::_internal::search::iterative_deepening::iterative_deepening_search::{ImmutableSearchData, ImmutableSearchDataConstructionOptions, IterativeDeepeningSearch};
use crate::_internal::search::iterative_deepening::search_adaptations::StoredSearchAdaptations;
use crate::experimental_lib_api::derived_puzzle_search_phase::DerivedPuzzleSearchPhase;
use crate::scramble::puzzles::definitions::{fto_kpuzzle, fto_phase1_search_kpuzzle};
use crate::scramble::scramble_search::move_list_from_vec;

#[derive(Clone, Debug)]
pub(crate) struct FTOPhase1PatternDeriver {}

impl PatternDeriver<KPuzzle> for FTOPhase1PatternDeriver {
    type DerivedPattern = KPattern;

    fn derive_pattern(&self, source_puzzle_pattern: &KPattern) -> Option<Self::DerivedPattern> {
        let kpuzzle = fto_phase1_search_kpuzzle();
        let mut pattern = kpuzzle.default_pattern();
        let centers_map = [-1, -1, -1, -1, -1, 0, 1, 2, 3, 4, 5, 6, 7, 8, -1, -1, -1, 9, 10, -1, -1, 11, -1, -1];

        let fto_centers_orbit = &fto_kpuzzle().data.ordered_orbit_info[1];
        let fto_phase1_centers_orbit = &fto_phase1_search_kpuzzle().data.ordered_orbit_info[0];

        for i in 0..24{
            if centers_map[i] != -1{
                let center_value = centers_map[source_puzzle_pattern.get_piece(fto_centers_orbit, i as u8) as usize];
                let masked_center_value = match center_value {
                    1 | 3 | 9 => {1} // 1, 3, 9 are the indices of the D face centers
                    _ => {0}
                };
                pattern.set_piece(fto_phase1_centers_orbit, centers_map[i] as u8,
                                  masked_center_value as u8)
            }
        }

        let fto_edges_orbit = &fto_kpuzzle().data.ordered_orbit_info[2];
        let fto_phase1_edges_orbit = &fto_phase1_search_kpuzzle().data.ordered_orbit_info[1];

        for i in 0..12 {
            let edge_value = source_puzzle_pattern.get_piece(fto_edges_orbit, i);
            let masked_edge_value = match edge_value{
                1|3|5 => {edge_value}
                _ => {0}
            };

            pattern.set_piece(fto_phase1_edges_orbit, i, masked_edge_value);
        }

        Some(pattern)
    }
}

pub(crate) type FTOPhase1Puzzle = UnenumeratedDerivedPatternPuzzle<KPuzzle, KPuzzle, FTOPhase1PatternDeriver>;

pub(crate) struct FTOPhase1Search {
    derived_puzzle_search_phase: DerivedPuzzleSearchPhase<KPuzzle, FTOPhase1Puzzle>,
}

impl Default for FTOPhase1Puzzle {
    fn default() -> Self {
        let pattern_deriver = FTOPhase1PatternDeriver {};

        UnenumeratedDerivedPatternPuzzle {
            source_puzzle: fto_kpuzzle().clone(),
            derived_puzzle: fto_phase1_search_kpuzzle().clone(),
            pattern_deriver,
        }
    }
}

impl HashablePatternPuzzle for FTOPhase1Puzzle {
    fn pattern_hash_u64(&self, pattern: &Self::Pattern) -> u64 {
        self.derived_puzzle.pattern_hash_u64(pattern)
    }
}

pub(crate) fn phase1_search_phase() -> FTOPhase1Search{

    let fto_phase1_puzzle = FTOPhase1Puzzle::default();

    let phase1_generator_moves = move_list_from_vec(vec!["R", "L", "U", "D", "F", "B", "BR", "BL"]);

    let phase1_target_patterns = [
        parse_alg!(""),
        parse_alg!("D"),
        parse_alg!("D'"),
    ]
        .map(|alg| {
            // TODO: figure out a way to derive before alg application?
            fto_phase1_puzzle
                .derive_pattern(
                    &fto_kpuzzle()
                        .default_pattern()
                        .apply_alg(alg)
                        .unwrap(),
                )
                .unwrap()
        }).to_vec();

    let search = IterativeDeepeningSearch::<FTOPhase1Puzzle>::new_with_hash_prune_table(
        ImmutableSearchData::try_from_common_options_with_auto_search_generators(
            fto_phase1_puzzle.clone(),
            phase1_generator_moves,
            phase1_target_patterns,
            Default::default()
        ).unwrap(),
        StoredSearchAdaptations::default(),
        HashPruneTableSizeBounds::default()
    );

    FTOPhase1Search{
        derived_puzzle_search_phase:
        DerivedPuzzleSearchPhase::new(
            "FTO Phase 1".to_owned(),
            FTOPhase1Puzzle::default(),
            search,
            IndividualSearchOptions::default()
        )
    }
}

#[cfg(test)]
mod tests {
    use cubing::alg::parse_alg;
    use crate::_internal::search::coordinates::pattern_deriver::PatternDeriver;
    use crate::experimental_lib_api::SearchPhase;
    use crate::scramble::puzzles::definitions::{fto_kpuzzle, fto_phase1_search_kpuzzle};
    use crate::scramble::puzzles::fto::phase1::{phase1_search_phase, FTOPhase1PatternDeriver};

    #[test]
    fn test() {
        let deriver = FTOPhase1PatternDeriver{};
        let pattern = deriver.derive_pattern(&fto_kpuzzle().default_pattern()).unwrap();
        assert_eq!(pattern, fto_phase1_search_kpuzzle().default_pattern());
    }

    #[test]
    fn test_scrambled_to_solved(){
        let kpuzzle = fto_phase1_search_kpuzzle();
        let mut pattern = kpuzzle.default_pattern();
        pattern.apply_alg(parse_alg!("L R L' B' L' B' D' U' B' U B D U' R' D R' L U' L D' BL' B U B' BR' F BL D' L' R' D' B R D' R' F' D F' R B F L B L R F' L D BL B F' U' R D U B L' BR' F BL' D'")).unwrap();
        assert_eq!(pattern, kpuzzle.default_pattern());
    }

    #[test]
    fn test_phase1_search(){
        let alg = parse_alg!("R B D' R D L' R' D' BR' R' D' BR B' L D R' BR' R BR' B' R F' D F BL' D U'");
        let kpattern = fto_kpuzzle().default_pattern().apply_alg(alg).unwrap();

        let mut phase1 = phase1_search_phase();
        let mut solutions = phase1.derived_puzzle_search_phase.solutions(&kpattern).unwrap();

        let s = solutions.next().unwrap();
        print!("{}", s);
    }
}


