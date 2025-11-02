use crate::countdown::countdown;

#[derive(Debug)]
pub struct HanoiTower {
    start: Vec<i64>,
    temp: Vec<i64>,
    destination: Vec<i64>,
}

impl HanoiTower {
    fn clone(&self) -> HanoiTower {
        HanoiTower {
            start: self.start.clone(),
            temp: self.temp.clone(),
            destination: self.destination.clone(),
        }
    }
    pub fn new(layer: i64) -> HanoiTower {
        let list_numbers_to_zero = countdown(layer);
        let list_numbers_filtered_zero = list_numbers_to_zero
            .into_iter()
            .filter(|x| *x != 0_i64)
            .collect();
        return HanoiTower {
            start: list_numbers_filtered_zero,
            temp: vec![],
            destination: vec![],
        };
    }
}
pub fn solve_hanoi_tower(tower_hanoi: &HanoiTower) -> Vec<HanoiTower> {
    let mut result: Vec<HanoiTower> = vec![];
    let mut hanoi_tower_state: HanoiTower = tower_hanoi.clone();
    // solve for 1 price
    if let Some(disk) = hanoi_tower_state.start.pop() {
        hanoi_tower_state.destination.push(disk);
    }
    result.push(hanoi_tower_state.clone());
    if let Some(disk) = hanoi_tower_state.start.pop() {
        hanoi_tower_state.temp.push(disk);
    }
    if let Some(disk) = hanoi_tower_state.destination.pop() {
        hanoi_tower_state.start.push(disk);
    }
    result.push(hanoi_tower_state.clone());

    if let Some(disk) = hanoi_tower_state.temp.pop() {
        hanoi_tower_state.destination.push(disk);
    }
    result.push(hanoi_tower_state.clone());
    if let Some(disk) = hanoi_tower_state.start.pop() {
        hanoi_tower_state.destination.push(disk);
    }
    result.push(hanoi_tower_state.clone());
    // end solve for 2 price
    result
}
