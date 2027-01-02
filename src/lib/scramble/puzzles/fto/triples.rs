use std::collections::{VecDeque, HashSet};
use cubing::alg::{parse_alg, Move};
use cubing::kpuzzle::{KPattern, KPuzzle};
use crate::_internal::canonical_fsm::search_generators::Generators::Default;
use crate::_internal::puzzle_traits::puzzle_traits::SemiGroupActionPuzzle;
use crate::_internal::search::coordinates::graph_enumerated_derived_pattern_puzzle::{DerivedPatternIndex, GraphEnumeratedDerivedPatternPuzzle};
use crate::_internal::search::coordinates::graph_enumerated_derived_pattern_puzzle_prune_table::GraphEnumeratedDerivedPatternPuzzlePruneTable;
use crate::_internal::search::coordinates::pattern_deriver::{DerivedPuzzle, PatternDeriver};
use crate::_internal::search::iterative_deepening::individual_search::IndividualSearchOptions;
use crate::_internal::search::iterative_deepening::iterative_deepening_search::{ImmutableSearchData, ImmutableSearchDataConstructionOptions, IterativeDeepeningSearch};
use crate::_internal::search::iterative_deepening::search_adaptations::StoredSearchAdaptations;
use crate::_internal::search::mask_pattern::apply_mask;
use crate::_internal::search::prune_table_trait::{Depth, PruneTable};
use crate::experimental_lib_api::{CompoundDerivedPuzzle, CompoundPuzzle};
use crate::experimental_lib_api::derived_puzzle_search_phase::DerivedPuzzleSearchPhase;
use crate::scramble::puzzles::definitions::{fto_kpuzzle, fto_phase2_bl_triples_kpattern, fto_phase2_br_triples_kpattern, fto_phase2_f_triples_kpattern, fto_phase2_u_triples_kpattern};
use crate::scramble::scramble_search::move_list_from_vec;

#[derive(Clone, Debug)]
enum FTOTripleFace {U, F, BR, BL }

#[derive(Clone, Debug)]
struct FTOPhase2TriplesPatternDeriver {
    face : FTOTripleFace
}

impl FTOPhase2TriplesPatternDeriver {
    fn new(face : FTOTripleFace) -> Self{
        Self{face}
    }
}

impl PatternDeriver for FTOPhase2TriplesPatternDeriver {
    type DerivedPattern = KPattern;

    fn derive_pattern(&self, source_puzzle_pattern: &KPattern) -> Option<Self::DerivedPattern> {
        let mask = match self.face{
            FTOTripleFace::U => {fto_phase2_u_triples_kpattern()}
            FTOTripleFace::F => {fto_phase2_f_triples_kpattern()}
            FTOTripleFace::BR => {fto_phase2_br_triples_kpattern()}
            FTOTripleFace::BL => {fto_phase2_bl_triples_kpattern()}
        };

        let masked_kpattern = apply_mask(source_puzzle_pattern, mask).unwrap();

        Some(masked_kpattern)
    }
}

type FTOPhase2Triples1xPuzzle = GraphEnumeratedDerivedPatternPuzzle<KPuzzle, FTOPhase2TriplesPatternDeriver>;

impl PatternDeriver for FTOPhase2Triples1xPuzzle{
    type DerivedPattern = DerivedPatternIndex<FTOPhase2Triples1xPuzzle>;

    fn derive_pattern(&self, source_puzzle_pattern: &KPattern) -> Option<Self::DerivedPattern> {
        match self.full_pattern_to_derived_pattern(source_puzzle_pattern) {
            Ok(derived_pattern) => { Some(derived_pattern) }
            Err(_) => { None }
        }
    }
}

impl DerivedPuzzle<KPuzzle> for FTOPhase2Triples1xPuzzle{

}

fn graph_enumerate_solved_triples() -> Vec<KPattern>{
    let kpuzzle = fto_kpuzzle();
    let default_pattern = kpuzzle.default_pattern();
    let pattern_deriver = FTOPhase2TriplesPatternDeriver::new(FTOTripleFace::U); // U is an arbitrary choice.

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
    fn new_with_pattern_deriver(pattern_deriver : FTOPhase2TriplesPatternDeriver) -> Self{
        let kpuzzle = fto_kpuzzle();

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

type FTOPhase2Triples2xPuzzle = CompoundDerivedPuzzle<KPuzzle, FTOPhase2Triples1xPuzzle, FTOPhase2Triples1xPuzzle>;

impl FTOPhase2Triples2xPuzzle {
    fn new_from_pattern_derivers(pattern_deriver_0: FTOPhase2TriplesPatternDeriver, pattern_deriver_1: FTOPhase2TriplesPatternDeriver) -> Self{
        let kpuzzle0 = FTOPhase2Triples1xPuzzle::new_with_pattern_deriver(pattern_deriver_0);
        let kpuzzle1 = FTOPhase2Triples1xPuzzle::new_with_pattern_deriver(pattern_deriver_1);

        let compound_puzzle = CompoundPuzzle{ tpuzzle0: kpuzzle0, tpuzzle1: kpuzzle1 };
        let compound_derived_puzzle = CompoundDerivedPuzzle::from(compound_puzzle);

        compound_derived_puzzle
    }
}

type FTOPhase2Triples4xPuzzle = CompoundDerivedPuzzle<KPuzzle, FTOPhase2Triples2xPuzzle, FTOPhase2Triples2xPuzzle>;

impl FTOPhase2Triples4xPuzzle {
    fn new_from_pattern_derivers(pattern_deriver_0: FTOPhase2TriplesPatternDeriver, pattern_deriver_1: FTOPhase2TriplesPatternDeriver, pattern_deriver_2: FTOPhase2TriplesPatternDeriver, pattern_deriver_3: FTOPhase2TriplesPatternDeriver) -> Self{
        let kpuzzle0 = FTOPhase2Triples2xPuzzle::new_from_pattern_derivers(pattern_deriver_0, pattern_deriver_1);
        let kpuzzle1 = FTOPhase2Triples2xPuzzle::new_from_pattern_derivers(pattern_deriver_2, pattern_deriver_3);

        let compound_puzzle = CompoundPuzzle{ tpuzzle0: kpuzzle0, tpuzzle1: kpuzzle1 };
        let compound_derived_puzzle = CompoundDerivedPuzzle::from(compound_puzzle);

        compound_derived_puzzle
    }
}

struct FTOPhase2TriplesPruningTable{
    pruning_table_0 : GraphEnumeratedDerivedPatternPuzzlePruneTable<KPuzzle, FTOPhase2TriplesPatternDeriver>,
    pruning_table_1 : GraphEnumeratedDerivedPatternPuzzlePruneTable<KPuzzle, FTOPhase2TriplesPatternDeriver>,
    pruning_table_2 : GraphEnumeratedDerivedPatternPuzzlePruneTable<KPuzzle, FTOPhase2TriplesPatternDeriver>,
    pruning_table_3 : GraphEnumeratedDerivedPatternPuzzlePruneTable<KPuzzle, FTOPhase2TriplesPatternDeriver>,
}

impl PruneTable<FTOPhase2Triples4xPuzzle> for FTOPhase2TriplesPruningTable{
    fn lookup(&self, pattern: &<CompoundDerivedPuzzle<KPuzzle, CompoundDerivedPuzzle<KPuzzle, GraphEnumeratedDerivedPatternPuzzle<KPuzzle, FTOPhase2TriplesPatternDeriver>, GraphEnumeratedDerivedPatternPuzzle<KPuzzle, FTOPhase2TriplesPatternDeriver>>, CompoundDerivedPuzzle<KPuzzle, GraphEnumeratedDerivedPatternPuzzle<KPuzzle, FTOPhase2TriplesPatternDeriver>, GraphEnumeratedDerivedPatternPuzzle<KPuzzle, FTOPhase2TriplesPatternDeriver>>> as SemiGroupActionPuzzle>::Pattern) -> Depth {
        todo!()
    }

    fn extend_for_search_depth(&mut self, search_depth: Depth, approximate_num_entries: usize) {
        todo!()
    }
}

fn fto_compound_pruning_table(puzzle : FTOPhase2Triples4xPuzzle) {
    let pruning_table = GraphEnumeratedDerivedPatternPuzzlePruneTable::new(puzzle.compound_puzzle.tpuzzle0.compound_puzzle.tpuzzle0.clone());

}

pub fn fto_triples_phase2_search() -> DerivedPuzzleSearchPhase<KPuzzle, FTOPhase2Triples1xPuzzle> {
    let generator_moves = move_list_from_vec(vec!["R", "L", "U", "D", "B"]);

    let pattern_deriver = FTOPhase2TriplesPatternDeriver::new(FTOTripleFace::U);
    let puzzle = FTOPhase2Triples1xPuzzle::new_with_pattern_deriver(pattern_deriver);

    let target_patterns = graph_enumerate_solved_triples().iter().map(
        |x| puzzle.full_pattern_to_derived_pattern(x).unwrap()
    ).collect();

    let pruning_table = GraphEnumeratedDerivedPatternPuzzlePruneTable::new(puzzle.clone());


    let ida = IterativeDeepeningSearch::new(
        ImmutableSearchData::try_from_common_options_with_auto_search_generators(
            puzzle.clone(),
            generator_moves,
            target_patterns,
            ImmutableSearchDataConstructionOptions::default()
        ).unwrap(),
        StoredSearchAdaptations::default(),
        Box::new(pruning_table)
    );

    DerivedPuzzleSearchPhase::new(
        "Solve White FTO Triples".to_string(),
        puzzle,
        ida,
        IndividualSearchOptions::default()
    )
}

#[cfg(test)]
mod tests {
    use cubing::alg::parse_alg;
    use crate::_internal::search::coordinates::pattern_deriver::PatternDeriver;
    use crate::experimental_lib_api::SearchPhase;
    use crate::scramble::puzzles::definitions::{fto_kpuzzle, fto_phase2_u_triples_kpattern};
    use crate::scramble::puzzles::fto::triples::{fto_triples_phase2_search, graph_enumerate_solved_triples, FTOPhase2TriplesPatternDeriver, FTOPhase2Triples1xPuzzle, FTOTripleFace};

    #[test]
    fn test_fto_phase2_solved_triples_bfs(){
        let solved_triples = graph_enumerate_solved_triples();
        assert_eq!(solved_triples.len(), 160); // 160 is the number gotten from tnoodle-lib
    }

    #[test]
    fn test_search(){
        let mut search_phase = fto_triples_phase2_search();
        let kpuzzle = fto_kpuzzle();
        let kpattern = kpuzzle.default_pattern().apply_alg(parse_alg!("R D' B R' D' L' B' L BR B D BR D L' BR' B' L D' R' BL' U' L' F' R' BL' L B L U D F' BL' B BR'")).unwrap();

        let mut search_iterator = search_phase.solutions(&kpattern).unwrap();
        let solution = search_iterator.next().unwrap();

        println!("{}", solution);

    }

    #[test]
    fn test_mask(){
        let solved_kpattern = fto_kpuzzle().default_pattern();

        let deriver_u = FTOPhase2TriplesPatternDeriver::new(FTOTripleFace::U);
        let deriver_f = FTOPhase2TriplesPatternDeriver::new(FTOTripleFace::F);
        let deriver_br = FTOPhase2TriplesPatternDeriver::new(FTOTripleFace::BR);
        let deriver_bl = FTOPhase2TriplesPatternDeriver::new(FTOTripleFace::BL);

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