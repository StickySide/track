use thiserror::Error;

use chrono::{Local, NaiveDate};
use serde::{Deserialize, Serialize};

<<<<<<< HEAD
#[derive(Error, Debug)]
pub enum TrackError {
    #[error("Serialization error: {0}")]
    JsonSerde(#[from] serde_json::Error),
    #[error("Unable to find habit: {0}")]
    UnableToFindHabit(String),
    #[error("IO Error: {0}")]
    IOError(#[from] std::io::Error),
}
=======
#[derive(Debug)]
pub enum TrackError {
    NoArguments,
    NoSecondArgument,
    JsonSerde(serde_json::Error),
    UnknownArgument(String),
    UnableToFindHabit(String),
    IOError(std::io::Error),
}

impl std::fmt::Display for TrackError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> fmt::Result {
        match self {
            TrackError::NoSecondArgument => write!(f, "No second argument"),
            TrackError::NoArguments => write!(f, "No arguments"),
            TrackError::JsonSerde(err) => write!(f, "Serializer error: {err}"),
            TrackError::UnknownArgument(arg) => write!(f, "Unknown argument: {arg}"),
            TrackError::UnableToFindHabit(habit) => write!(f, "Unable to find habit: {habit}"),
            TrackError::IOError(err) => write!(f, "IO Error: {err}"),
        }
    }
}

// impl From<serde_json::Error> for TrackError {
//     fn from(err: serde_json::Error) -> Self {
//         TrackError::JsonSerde(err)
//     }
// }

// impl From<std::io::Error> for TrackError {
//     fn from(err: std::io::Error) -> Self {
//         TrackError::IOError(err)
//     }
// }

impl std::error::Error for TrackError {}
>>>>>>> anyhow

#[derive(Debug, Serialize, Deserialize)]
pub struct Habit {
    pub name: String,
    pub completed_date: Option<NaiveDate>,
}

impl Habit {
    pub fn new(name: String) -> Self {
        Habit {
            name,
            completed_date: None,
        }
    }

    pub fn complete(&mut self) {
        let current_date = Local::now().date_naive();
        match self.completed_date {
            Some(completed_date) => {
                if current_date > completed_date {
                    self.completed_date = Some(current_date)
                }
            }
            None => self.completed_date = Some(current_date),
        }
    }
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Habits {
    habits: Vec<Habit>,
}

impl Habits {
    pub fn new() -> Self {
        Habits { habits: Vec::new() }
    }

    pub fn list(&self) {
        if self.habits.len() == 0 {
            println!("No habits logged")
        } else {
            for habit in &self.habits {
                let completed = match habit.completed_date {
                    Some(x) => x.to_string(),
                    None => "Never".to_string(),
                };
                println!("{} Completed: {}", habit.name, completed);
            }
        }
    }

    pub fn add(&mut self, name: String) {
        self.habits.push(Habit::new(name))
    }

    pub fn remove(&mut self, name: String) -> Result<(), TrackError> {
        if let Some(i) = self
            .habits
            .iter()
            .position(|x| x.name.to_ascii_lowercase() == name.to_ascii_lowercase())
        {
            self.habits.remove(i);
            Ok(())
        } else {
            Err(TrackError::UnableToFindHabit(name))
        }
    }

    pub fn complete(&mut self, name: String) -> Result<(), TrackError> {
        if let Some(habit) = self
            .habits
            .iter_mut()
            .find(|x| x.name.to_ascii_lowercase() == name.to_ascii_lowercase())
        {
            habit.complete();
            Ok(())
        } else {
            Err(TrackError::UnableToFindHabit(name))
        }
    }
}

impl Default for Habits {
    fn default() -> Self {
        Self::new()
    }
}
