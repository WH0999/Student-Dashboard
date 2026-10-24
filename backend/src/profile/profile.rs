pub struct Profile {
    name: String,
    dhbw: String,
    course: String,
    train: String,
}

impl Profile {
    pub fn new(name: &str, dhbw: &str, course: &str, train: &str) -> Self {
        Self {
            name: name.to_string(),
            dhbw: dhbw.to_string(),
            course: course.to_string(),
            train: train.to_string(),
        }
    }

    pub fn get_name(&self) -> &str {
        &self.name
    }

    pub fn get_course(&self) -> &str {
        &self.course
    }

    pub fn get_dhbw(&self) -> &str {
        &self.dhbw
    }

    pub fn get_train_stop(&self) -> &str {
        &self.train
    }
}
