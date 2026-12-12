#[derive(Clone)]
pub struct Binding {
    pub bytes: Vec<u8>,
    pub action: String,
}
#[derive(Debug, PartialEq)]
pub enum InputAction {
    Forward(Vec<u8>),
    Action(String, Vec<u8>),
    Focus(bool),
}
#[derive(Default)]
pub struct InputRouter {
    pending: Vec<u8>,
    pasting: bool,
    detached: bool,
}
const START: &[u8] = b"\x1b[200~";
const END: &[u8] = b"\x1b[201~";
fn forward(result: &mut Vec<InputAction>, data: Vec<u8>) {
    if data.is_empty() {
        return;
    }
    if let Some(InputAction::Forward(prior)) = result.last_mut() {
        prior.extend(data);
    } else {
        result.push(InputAction::Forward(data));
    }
}
impl InputRouter {
    pub fn detach(&mut self) -> Vec<u8> {
        self.detached = true;
        self.pasting = false;
        std::mem::take(&mut self.pending)
    }
    pub fn route(&mut self, data: &[u8], bindings: &[Binding]) -> Vec<InputAction> {
        if self.detached {
            return if data.is_empty() {
                Vec::new()
            } else {
                vec![InputAction::Forward(data.to_vec())]
            };
        }
        self.pending.extend_from_slice(data);
        let mut result = Vec::new();
        while !self.pending.is_empty() {
            if self.pasting {
                if let Some(end) = self.pending.windows(END.len()).position(|part| part == END) {
                    forward(&mut result, self.pending.drain(..end + END.len()).collect());
                    self.pasting = false;
                    continue;
                }
                let len = self.pending.len().saturating_sub(END.len() - 1);
                forward(&mut result, self.pending.drain(..len).collect());
                break;
            }
            if self.pending.starts_with(START) {
                forward(&mut result, self.pending.drain(..START.len()).collect());
                self.pasting = true;
                continue;
            }
            if self.pending.starts_with(b"\x1b[I") || self.pending.starts_with(b"\x1b[O") {
                let focused = self.pending[2] == b'I';
                self.pending.drain(..3);
                result.push(InputAction::Focus(focused));
                continue;
            }
            if START.starts_with(&self.pending) {
                break;
            }
            if bindings.iter().any(|binding| {
                binding.bytes.len() > self.pending.len() && binding.bytes.starts_with(&self.pending)
            }) {
                break;
            }
            if let Some(binding) = bindings
                .iter()
                .filter(|binding| self.pending.starts_with(&binding.bytes))
                .max_by_key(|binding| binding.bytes.len())
            {
                // 未绑定的 CSI/SS3 序列必须完整转发，不能把开头的 ESC 当成菜单关闭键。
                if binding.bytes == b"\x1b"
                    && self.pending.len() > 1
                    && matches!(self.pending[1], b'[' | b'O')
                {
                    if let Some(end) = self
                        .pending
                        .iter()
                        .enumerate()
                        .skip(2)
                        .find(|(_, byte)| **byte >= 0x40 && **byte <= 0x7e)
                        .map(|(i, _)| i + 1)
                    {
                        forward(&mut result, self.pending.drain(..end).collect());
                        continue;
                    } else {
                        break;
                    }
                }
                let bytes = self.pending.drain(..binding.bytes.len()).collect();
                result.push(InputAction::Action(binding.action.clone(), bytes));
                continue;
            }
            forward(&mut result, vec![self.pending.remove(0)]);
        }
        result
    }
    pub fn flush(&mut self, bindings: &[Binding]) -> Vec<InputAction> {
        if self.pasting || self.pending.is_empty() {
            return Vec::new();
        }
        let bytes = std::mem::take(&mut self.pending);
        match bindings.iter().find(|binding| binding.bytes == bytes) {
            Some(binding) => vec![InputAction::Action(binding.action.clone(), bytes)],
            None => vec![InputAction::Forward(bytes)],
        }
    }
}

pub fn binding_bytes(binding: &str) -> Option<Vec<u8>> {
    let binding = binding
        .to_ascii_lowercase()
        .replace("control+", "ctrl+")
        .replace("option+", "alt+")
        .replace("arrow", "");
    if binding.contains("command+") || binding.contains("meta+") {
        return None;
    }
    let (alt, rest) = binding
        .strip_prefix("alt+")
        .map(|rest| (true, rest))
        .unwrap_or((false, &binding));
    let mut bytes = if let Some(rest) = rest.strip_prefix("ctrl+") {
        if rest.len() != 1 {
            return None;
        }
        vec![rest.as_bytes()[0] & 0x1f]
    } else {
        match rest {
            "enter" => vec![13],
            "tab" => vec![9],
            "esc" => vec![27],
            "up" => b"\x1b[A".to_vec(),
            "down" => b"\x1b[B".to_vec(),
            "right" => b"\x1b[C".to_vec(),
            "left" => b"\x1b[D".to_vec(),
            "shift+tab" => b"\x1b[Z".to_vec(),
            "backspace" => vec![127],
            one if one.len() == 1 => one.as_bytes().to_vec(),
            _ => return None,
        }
    };
    if alt {
        bytes.insert(0, 27);
    }
    Some(bytes)
}
