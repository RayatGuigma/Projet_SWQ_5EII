use crate::evaluation::evaluate_episode;
use crate::CartPole;
use rand::*;

// const POPULATION_SIZE : usize = 200;
// const MAX_ITERATIONS : usize = 1000;

// pub fn select_population(program_population: &Vec<u64>, max_iterations: usize) -> Vec<u64> {
    pub fn select_population(program_population: &Vec<u64>, env: &mut CartPole, max_iterations: usize) -> Vec<u64> {
    let mut program_scores: Vec<(u64, f32)> = Vec::new();

    for i in 0..program_population.len() {
        program_scores.push((
            program_population[i],
            evaluate_episode(program_population[i], env, max_iterations)
        ));
    }

    program_scores.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap());

    let mut most_fit_programs: Vec<u64> = Vec::new();

    for i in 0..(program_population.len() / 2) {
        most_fit_programs.push(program_scores[i].0);
    }

    return most_fit_programs;
}


#[cfg(test)]
mod tests {
    // use env::{Environment, cartpole::CartPole};

use env::{Environment, cartpole::CartPole};

use crate::selection::select_population;
use rand::*;

    #[test]
    fn test_selection() {
        let mut env = CartPole::default();
        // let mut rng = rng();
        
        // let (state, score, cond) = env.step(-5.0, &mut rng);

        let p: Vec<u64> = vec![14, 19, 12, 20, 16, 17, 10, 30, 0, 6];

        // let new_p = p.clone();
        let new_p : Vec<u64> = select_population(&p, &mut env, 200);

        for i in 0..new_p.len() {
            print!("{} ", new_p[i]);
        }
        println!();
    }
}