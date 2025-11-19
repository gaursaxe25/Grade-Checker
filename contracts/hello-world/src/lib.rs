#![no_std]
use soroban_sdk::{contract, contractimpl, symbol_short, Env, Map, String};

#[contract]
pub struct Contract;

#[contractimpl]
impl Contract {
    // Set grade
    pub fn set_grade(env: Env, student: String, grade: String) {
        let key = symbol_short!("grades");
        let mut grades_map: Map<String, String> = env
            .storage()
            .instance()
            .get(&key)
            .unwrap_or(Map::new(&env));
        
        grades_map.set(student.clone(), grade);
        env.storage().instance().set(&key, &grades_map);
    }

    // Check grade
    pub fn check_grade(env: Env, student: String) -> String {
        let key = symbol_short!("grades");
        let grades_map: Map<String, String> = env
            .storage()
            .instance()
            .get(&key)
            .unwrap_or(Map::new(&env));
        
        grades_map.get(student).unwrap_or(String::from_str(&env, ""))
    }
}
