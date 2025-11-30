//! 16-level call stack implementation for the CHIP-8 emulator.
//!
//! The CHIP-8 has a 16-level stack for storing return addresses
//! when calling subroutines (CALL instruction, opcode 2NNN).

use thiserror::Error;

/// Maximum number of stack levels.
pub const STACK_SIZE: usize = 16;

/// Errors that can occur during stack operations.
#[derive(Debug, Error, PartialEq)]
pub enum StackError {
    /// Attempted to push onto a full stack.
    #[error("stack overflow: cannot push, stack is full ({} levels)", STACK_SIZE)]
    Overflow,

    /// Attempted to pop from an empty stack.
    #[error("stack underflow: cannot pop, stack is empty")]
    Underflow,
}

/// 16-level call stack for subroutine return addresses.
#[derive(Debug, Clone)]
pub struct Stack {
    /// The stack data array.
    data: [u16; STACK_SIZE],
    /// Stack pointer (points to the next free slot).
    sp: usize,
}

impl Default for Stack {
    fn default() -> Self {
        Self::new()
    }
}

impl Stack {
    /// Create a new empty stack.
    pub fn new() -> Self {
        Self {
            data: [0; STACK_SIZE],
            sp: 0,
        }
    }

    /// Push a value onto the stack.
    ///
    /// # Arguments
    ///
    /// * `value` - The 16-bit address to push (typically a return address)
    ///
    /// # Returns
    ///
    /// Ok(()) on success, or StackError::Overflow if the stack is full.
    pub fn push(&mut self, value: u16) -> Result<(), StackError> {
        if self.sp >= STACK_SIZE {
            return Err(StackError::Overflow);
        }
        self.data[self.sp] = value;
        self.sp += 1;
        Ok(())
    }

    /// Pop a value from the stack.
    ///
    /// # Returns
    ///
    /// The top value on the stack, or StackError::Underflow if empty.
    pub fn pop(&mut self) -> Result<u16, StackError> {
        if self.sp == 0 {
            return Err(StackError::Underflow);
        }
        self.sp -= 1;
        Ok(self.data[self.sp])
    }

    /// Check if the stack is empty.
    pub fn is_empty(&self) -> bool {
        self.sp == 0
    }

    /// Check if the stack is full.
    pub fn is_full(&self) -> bool {
        self.sp >= STACK_SIZE
    }

    /// Get the current stack depth (number of items).
    pub fn len(&self) -> usize {
        self.sp
    }

    /// Peek at the top value without removing it.
    ///
    /// # Returns
    ///
    /// The top value, or None if the stack is empty.
    pub fn peek(&self) -> Option<u16> {
        if self.sp == 0 {
            None
        } else {
            Some(self.data[self.sp - 1])
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use pretty_assertions::assert_eq;

    #[test]
    fn new_stack_is_empty() {
        let stack = Stack::new();
        assert!(stack.is_empty());
        assert_eq!(stack.len(), 0);
    }

    #[test]
    fn new_stack_is_not_full() {
        let stack = Stack::new();
        assert!(!stack.is_full());
    }

    #[test]
    fn push_increases_length() {
        let mut stack = Stack::new();
        stack.push(0x200).unwrap();
        assert_eq!(stack.len(), 1);
        assert!(!stack.is_empty());
    }

    #[test]
    fn pop_returns_pushed_value() {
        let mut stack = Stack::new();
        stack.push(0x300).unwrap();
        let value = stack.pop().unwrap();
        assert_eq!(value, 0x300);
    }

    #[test]
    fn pop_decreases_length() {
        let mut stack = Stack::new();
        stack.push(0x200).unwrap();
        stack.pop().unwrap();
        assert_eq!(stack.len(), 0);
        assert!(stack.is_empty());
    }

    #[test]
    fn stack_is_lifo() {
        let mut stack = Stack::new();
        stack.push(0x100).unwrap();
        stack.push(0x200).unwrap();
        stack.push(0x300).unwrap();

        assert_eq!(stack.pop().unwrap(), 0x300);
        assert_eq!(stack.pop().unwrap(), 0x200);
        assert_eq!(stack.pop().unwrap(), 0x100);
    }

    #[test]
    fn pop_empty_stack_returns_underflow() {
        let mut stack = Stack::new();
        let result = stack.pop();
        assert_eq!(result, Err(StackError::Underflow));
    }

    #[test]
    fn push_full_stack_returns_overflow() {
        let mut stack = Stack::new();

        // Fill the stack
        for i in 0..STACK_SIZE {
            stack.push(i as u16).unwrap();
        }

        assert!(stack.is_full());

        // Try to push one more
        let result = stack.push(0xFFFF);
        assert_eq!(result, Err(StackError::Overflow));
    }

    #[test]
    fn stack_can_hold_max_items() {
        let mut stack = Stack::new();

        for i in 0..STACK_SIZE {
            stack.push(i as u16).unwrap();
        }

        assert_eq!(stack.len(), STACK_SIZE);
        assert!(stack.is_full());

        // Verify all values can be popped in reverse order
        for i in (0..STACK_SIZE).rev() {
            assert_eq!(stack.pop().unwrap(), i as u16);
        }

        assert!(stack.is_empty());
    }

    #[test]
    fn peek_returns_top_without_removing() {
        let mut stack = Stack::new();
        stack.push(0x123).unwrap();
        stack.push(0x456).unwrap();

        assert_eq!(stack.peek(), Some(0x456));
        assert_eq!(stack.len(), 2); // Length unchanged
        assert_eq!(stack.peek(), Some(0x456)); // Same value
    }

    #[test]
    fn peek_empty_stack_returns_none() {
        let stack = Stack::new();
        assert_eq!(stack.peek(), None);
    }

    #[test]
    fn stack_handles_typical_call_return_pattern() {
        let mut stack = Stack::new();

        // Simulate: main calls func_a at 0x300, which calls func_b at 0x400
        stack.push(0x202).unwrap(); // Return address for func_a
        stack.push(0x304).unwrap(); // Return address for func_b

        // Return from func_b
        assert_eq!(stack.pop().unwrap(), 0x304);

        // Return from func_a
        assert_eq!(stack.pop().unwrap(), 0x202);

        assert!(stack.is_empty());
    }

    #[test]
    fn default_creates_empty_stack() {
        let stack = Stack::default();
        assert!(stack.is_empty());
        assert_eq!(stack.len(), 0);
    }
}
