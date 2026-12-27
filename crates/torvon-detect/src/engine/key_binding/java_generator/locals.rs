//! The local variables of a Java file and what each one is given, read in one pass over the
//! tree so that a hostile file costs no more than its length.

use std::collections::HashMap;

use tree_sitter::Node;

use super::MAX_NAME_BYTES;
use crate::engine::key_binding::Scope;
use crate::engine::match_capture::node_text;
use crate::engine::text_guard;
use crate::engine::value_resolver::resolve_number;

const SIZE_METHODS: [&str; 2] = ["initialize", "init"];

/// One declaration of a local variable.
struct Local<'tree> {
    block: usize,
    value: Option<Node<'tree>>,
    reassigned: bool,
    /// True once it is given a size.
    sized: bool,
    /// The first size it is given, when that one can be read.
    size: Option<u32>,
    /// True when it is given two sizes that are not the same.
    mixed: bool,
}

/// Every local of the file, and which one each size call of its own block is made on.
#[derive(Default)]
pub(super) struct Locals<'tree> {
    all: Vec<Local<'tree>>,
    calls: HashMap<usize, usize>,
}

/// The declarations in sight while the tree is walked.
#[derive(Default)]
struct Walk<'source, 'tree> {
    /// Declarations by name, the innermost last.
    visible: HashMap<&'source str, Vec<usize>>,
    /// The nodes above the current one, with the names declared in each.
    above: Vec<(Node<'tree>, Vec<&'source str>)>,
}

impl<'tree> Locals<'tree> {
    pub(super) fn read(scope: &Scope<'_, 'tree>) -> Self {
        let mut locals = Self::default();
        let mut walk = Walk::default();
        let mut cursor = scope.root.walk();
        loop {
            let node = cursor.node();
            locals.enter(scope, &mut walk, node);
            walk.above.push((node, Vec::new()));
            if cursor.goto_first_child() {
                continue;
            }
            loop {
                walk.leave();
                if cursor.goto_next_sibling() {
                    break;
                }
                if !cursor.goto_parent() {
                    return locals;
                }
            }
        }
    }

    /// The initializer of the local that `call` sizes with `bits`, when nothing else does
    /// otherwise.
    pub(super) fn generator_of(&self, call: Node<'_>, bits: u32) -> Option<Node<'tree>> {
        let local = self.all.get(*self.calls.get(&call.id())?)?;
        let sure = !local.reassigned && !local.mixed && local.size == Some(bits);
        local.value.filter(|_| sure)
    }

    fn enter<'source>(
        &mut self,
        scope: &Scope<'source, 'tree>,
        walk: &mut Walk<'source, 'tree>,
        node: Node<'tree>,
    ) {
        let text = |field: &str| {
            let child = node.child_by_field_name(field)?;
            node_text(child, scope.source, MAX_NAME_BYTES)
        };
        match node.kind() {
            "local_variable_declaration" => self.declare(scope, walk, node),
            "assignment_expression" => {
                if let Some(local) = text("left").and_then(|name| self.seen(walk, name)) {
                    local.reassigned = true;
                }
            }
            "method_invocation" => {
                let (Some(object), Some(method)) = (text("object"), text("name")) else {
                    return;
                };
                if SIZE_METHODS.contains(&method) {
                    self.size(scope, walk, node, object);
                }
            }
            _ => {}
        }
    }

    /// Records the declarators of a declaration that is a statement of a block.
    fn declare<'source>(
        &mut self,
        scope: &Scope<'source, 'tree>,
        walk: &mut Walk<'source, 'tree>,
        node: Node<'tree>,
    ) {
        let Some((above, names)) = walk.above.last_mut() else {
            return;
        };
        if above.kind() != "block" {
            return;
        }
        let block = above.id();
        let mut cursor = node.walk();
        for declarator in node.named_children(&mut cursor) {
            let name = declarator
                .child_by_field_name("name")
                .and_then(|name| node_text(name, scope.source, MAX_NAME_BYTES));
            let Some(name) = name else {
                continue;
            };
            walk.visible.entry(name).or_default().push(self.all.len());
            names.push(name);
            self.all.push(Local {
                block,
                value: declarator.child_by_field_name("value"),
                reassigned: false,
                sized: false,
                size: None,
                mixed: false,
            });
        }
    }

    fn seen(&mut self, walk: &Walk<'_, '_>, name: &str) -> Option<&mut Local<'tree>> {
        let index = *walk.visible.get(name)?.last()?;
        self.all.get_mut(index)
    }

    /// Notes the size `call` gives the local `name`, and whether the call is a statement of
    /// the block that declares it.
    fn size(&mut self, scope: &Scope<'_, 'tree>, walk: &Walk<'_, '_>, call: Node<'_>, name: &str) {
        let Some(&index) = walk.visible.get(name).and_then(|found| found.last()) else {
            return;
        };
        let bits = call
            .child_by_field_name("arguments")
            .and_then(|arguments| arguments.named_child(0))
            .and_then(|argument| resolve_number(argument, scope.source, scope.constants))
            .as_deref()
            .and_then(text_guard::key_size);
        let Some(local) = self.all.get_mut(index) else {
            return;
        };
        if local.sized {
            local.mixed |= local.size != bits;
        } else {
            (local.sized, local.size) = (true, bits);
        }
        let mut above = walk.above.iter().rev();
        let in_statement = above
            .next()
            .is_some_and(|n| n.0.kind() == "expression_statement");
        if in_statement && above.next().is_some_and(|n| n.0.id() == local.block) {
            self.calls.insert(call.id(), index);
        }
    }
}

impl Walk<'_, '_> {
    /// Leaves the current node: the names it declared are no longer in sight.
    fn leave(&mut self) {
        let Some((_, names)) = self.above.pop() else {
            return;
        };
        for name in names {
            if let Some(found) = self.visible.get_mut(name) {
                found.pop();
            }
        }
    }
}
