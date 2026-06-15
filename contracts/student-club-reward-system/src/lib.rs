#![no_std]

use soroban_sdk::{contract, contractimpl, contracttype, Env, String};

#[derive(Clone)]
#[contracttype]
pub struct Student {
    pub name: String,
    pub points: u32,
}

#[derive(Clone)]
#[contracttype]
pub enum DataKey {
    Student(String),
}

#[contract]
pub struct StudentClubContract;

#[contractimpl]
impl StudentClubContract {
    // Register a student
    pub fn register_student(
        env: Env,
        student_id: String,
        name: String,
    ) {
        let student = Student {
            name,
            points: 0,
        };

        env.storage()
            .persistent()
            .set(&DataKey::Student(student_id), &student);
    }

    // Get full student info
    pub fn get_student(
        env: Env,
        student_id: String,
    ) -> Student {
        env.storage()
            .persistent()
            .get(&DataKey::Student(student_id))
            .unwrap()
    }

    // Add reward points
    pub fn add_points(
        env: Env,
        student_id: String,
        amount: u32,
    ) {
        let mut student: Student = env
            .storage()
            .persistent()
            .get(&DataKey::Student(student_id.clone()))
            .unwrap();

        student.points += amount;

        env.storage()
            .persistent()
            .set(&DataKey::Student(student_id), &student);
    }

    // Get current points
    pub fn get_points(
        env: Env,
        student_id: String,
    ) -> u32 {
        let student: Student = env
            .storage()
            .persistent()
            .get(&DataKey::Student(student_id))
            .unwrap();

        student.points
    }

    // Redeem reward
    pub fn redeem_reward(
        env: Env,
        student_id: String,
        cost: u32,
    ) -> bool {
        let mut student: Student = env
            .storage()
            .persistent()
            .get(&DataKey::Student(student_id.clone()))
            .unwrap();

        if student.points < cost {
            return false;
        }

        student.points -= cost;

        env.storage()
            .persistent()
            .set(&DataKey::Student(student_id), &student);

        true
    }
}