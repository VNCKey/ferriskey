//! Estado del chat con el profesor.

use std::sync::{Arc, Mutex};

use crate::core::ai::{ChatMessage, Role};

pub type Slot<T> = Arc<Mutex<Option<T>>>;

#[derive(Default)]
pub struct ChatState {
    pub messages: Vec<ChatMessage>,
    pub input: String,
    /// Respuesta que está llegando; `Some` mientras el profesor "piensa".
    pub pending: Option<Slot<Result<String, String>>>,
    pub error: Option<String>,
    /// Chat flotante abierto en la teoría.
    pub floating_open: bool,
    /// Clave que el estudiante está escribiendo en Configuración.
    pub key_draft: String,
    /// Prueba de conexión en curso o su último resultado.
    pub test_pending: Option<Slot<Result<(), String>>>,
    pub test_result: Option<Result<(), String>>,
}

impl ChatState {
    pub fn is_waiting(&self) -> bool {
        self.pending.is_some()
    }

    pub fn push_student(&mut self, text: String) {
        self.error = None;
        self.messages.push(ChatMessage {
            role: Role::Student,
            text,
        });
    }

    /// Recoge la respuesta si ya llegó. Devuelve `true` si cambió algo.
    pub fn collect(&mut self) -> bool {
        let Some(slot) = &self.pending else {
            return false;
        };
        let Some(result) = slot.lock().ok().and_then(|mut slot| slot.take()) else {
            return false;
        };
        self.pending = None;
        match result {
            Ok(text) => self.messages.push(ChatMessage {
                role: Role::Teacher,
                text,
            }),
            Err(error) => self.error = Some(error),
        }
        true
    }

    pub fn collect_test(&mut self) -> bool {
        let Some(slot) = &self.test_pending else {
            return false;
        };
        let Some(result) = slot.lock().ok().and_then(|mut slot| slot.take()) else {
            return false;
        };
        self.test_pending = None;
        self.test_result = Some(result);
        true
    }

    pub fn clear(&mut self) {
        self.messages.clear();
        self.error = None;
    }
}
