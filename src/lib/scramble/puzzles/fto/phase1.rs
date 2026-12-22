use cubing::kpuzzle::{KPattern, KPuzzle};
use crate::_internal::search::coordinates::pattern_deriver::PatternDeriver;
use crate::scramble::puzzles::definitions::{fto_kpuzzle, fto_phase1_search_kpuzzle};

#[derive(Clone, Debug)]
pub(crate) struct FTOPhase1PatternDeriver {}

impl PatternDeriver<KPuzzle> for FTOPhase1PatternDeriver {
    type DerivedPattern = KPattern;

    fn derive_pattern(&self, source_puzzle_pattern: &KPattern) -> Option<Self::DerivedPattern> {
        let kpuzzle = fto_phase1_search_kpuzzle();
        let mut pattern = kpuzzle.default_pattern();
        let centers_map = [-1, -1, -1, -1, -1, 0, 1, 2, 3, 4, 5, 6, 7, 8, -1, -1, -1, 9, 10, -1, -1, 11, -1, -1];

        // transfer_orbit(source_puzzle_pattern, &fto_kpuzzle().data.ordered_orbit_info[2],
        //     &mut pattern, &kpuzzle.data.ordered_orbit_info[1]);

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
                2|4|6 => {edge_value}
                _ => {0}
            };

            pattern.set_piece(fto_phase1_edges_orbit, i, masked_edge_value);
        }

        Some(pattern)
    }
}


#[cfg(test)]
mod tests {
    use cubing::alg::parse_alg;
    use crate::_internal::search::coordinates::pattern_deriver::PatternDeriver;
    use crate::scramble::puzzles::definitions::{fto_kpuzzle, fto_phase1_search_kpuzzle};
    use crate::scramble::puzzles::fto::phase1::FTOPhase1PatternDeriver;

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
}
