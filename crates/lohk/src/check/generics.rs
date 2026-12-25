//! Generic procedures made concrete (D161). A generic procedure is checked once, with each type parameter a type of
//! its own; each set of types its calls fill in then gets a copy of it, an instance, with those types in place of the
//! parameters and names of its own, which is what's compiled and run. So a generic procedure runs exactly as the same
//! procedure written for those types would, with nothing looked up while it runs.

use std::collections::HashMap;

use super::tree::{
    Block, Conversion, Expression, ExpressionKind, HandleFallback, Inside, PathStep, Procedure, ProcedureId, Program,
    Statement, StatementKind, VariableId,
};
use super::types::{Type, TypeId};
use crate::message::{Message, Place};

/// The most instances a script's generic procedures may have.
const MOST_INSTANCES: usize = 10_000;

/// How deep the types an instance is made for may nest, so that a generic procedure calling itself with ever bigger
/// types, as `List<?Item>` growing into `List<List<?Item>>`, stops while loading, before walking its types could
/// overrun the host's stack (Building rule 1).
const DEEPEST_TYPE: u32 = 100;

/// What each part of a checked tree is visited for.
trait Visit {
    fn expression(&mut self, _expression: &mut Expression) {}
    fn variable(&mut self, _variable: &mut VariableId) {}
    fn type_id(&mut self, _type_id: &mut TypeId) {}
}

fn block(visit: &mut dyn Visit, block_: &mut Block) {
    for statement_ in block_ {
        statement(visit, statement_);
    }
}

fn inside(visit: &mut dyn Visit, path: &mut Inside) {
    for (variable, value) in &mut path.lets {
        visit.variable(variable);
        expression(visit, value);
    }
    visit.variable(&mut path.root);
    for step in &mut path.steps {
        if let PathStep::Item { index, .. } = step {
            expression(visit, index);
        }
    }
    for type_id in &mut path.types {
        visit.type_id(type_id);
    }
    visit.variable(&mut path.part);
}

#[cold]
fn statement(visit: &mut dyn Visit, statement_: &mut Statement) {
    match &mut statement_.kind {
        StatementKind::Inside { path, change } => {
            inside(visit, path);
            statement(visit, change);
        }
        StatementKind::Make { variable, value }
        | StatementKind::Set { variable, value }
        | StatementKind::SetField { variable, value, .. } => {
            visit.variable(variable);
            expression(visit, value);
        }
        StatementKind::SetItem { variable, index, value, .. } => {
            visit.variable(variable);
            expression(visit, index);
            expression(visit, value);
        }
        StatementKind::SetKey { variable, key, value } => {
            visit.variable(variable);
            expression(visit, key);
            expression(visit, value);
        }
        StatementKind::Evaluate(value) | StatementKind::Use(value) | StatementKind::Return(Some(value)) => {
            expression(visit, value);
        }
        StatementKind::If { branches, otherwise } => {
            for (condition, body) in branches {
                expression(visit, condition);
                block(visit, body);
            }
            if let Some(body) = otherwise {
                block(visit, body);
            }
        }
        StatementKind::While { condition, body } => {
            expression(visit, condition);
            block(visit, body);
        }
        StatementKind::ForRange { item, position, from, end, step, body, .. } => {
            visit.variable(item);
            if let Some((position, _)) = position {
                visit.variable(position);
            }
            expression(visit, from);
            expression(visit, end);
            if let Some(step) = step {
                expression(visit, step);
            }
            block(visit, body);
        }
        StatementKind::ForEach { item, position, source, body } => {
            visit.variable(item);
            if let Some((position, _)) = position {
                visit.variable(position);
            }
            expression(visit, source);
            block(visit, body);
        }
        StatementKind::Match { subject, arms } => {
            expression(visit, subject);
            for arm in arms {
                for (_, variable) in &mut arm.values {
                    visit.variable(variable);
                }
                block(visit, &mut arm.body);
            }
        }
        StatementKind::Break(_) | StatementKind::Return(None) | StatementKind::Fail(_) => {}
    }
}

/// Visits an expression's parts first, then the expression itself, so a call is seen with its arguments done.
fn expression(visit: &mut dyn Visit, expression_: &mut Expression) {
    match &mut expression_.kind {
        ExpressionKind::Error
        | ExpressionKind::Int(_)
        | ExpressionKind::BinRat(_)
        | ExpressionKind::Bool(_)
        | ExpressionKind::Text(_)
        | ExpressionKind::Number(_) => {}
        ExpressionKind::Variable(variable) => visit.variable(variable),
        ExpressionKind::Member { receiver: inner, .. }
        | ExpressionKind::Convert { value: inner, .. }
        | ExpressionKind::Sqrt(inner)
        | ExpressionKind::Negate(inner)
        | ExpressionKind::Not(inner)
        | ExpressionKind::ShowPlaces { value: inner, .. }
        | ExpressionKind::Repeat { value: inner, .. }
        | ExpressionKind::Try(inner)
        | ExpressionKind::MaybeCrash(inner) => expression(visit, inner),
        ExpressionKind::Land { value, target } => {
            expression(visit, value);
            visit.type_id(target);
        }
        ExpressionKind::Item { receiver: first, index: second, .. }
        | ExpressionKind::Lookup { dict: first, key: second }
        | ExpressionKind::Has { dict: first, key: second }
        | ExpressionKind::Split { text: first, by: second, .. }
        | ExpressionKind::Binary { left: first, right: second, .. }
        | ExpressionKind::MaybeOr { maybe: first, fallback: second } => {
            expression(visit, first);
            expression(visit, second);
        }
        ExpressionKind::Inside { path, change } => {
            inside(visit, path);
            expression(visit, change);
        }
        ExpressionKind::Call { arguments, types, .. } => {
            for argument in arguments {
                expression(visit, argument);
            }
            for type_id in types {
                visit.type_id(type_id);
            }
        }
        ExpressionKind::DoorCall { arguments: items, .. }
        | ExpressionKind::Maths { arguments: items, .. }
        | ExpressionKind::Join(items)
        | ExpressionKind::List(items) => {
            for item in items {
                expression(visit, item);
            }
        }
        ExpressionKind::BuildRecord { fields, .. } | ExpressionKind::BuildCase { fields, .. } => {
            for (_, value) in fields {
                expression(visit, value);
            }
        }
        ExpressionKind::Dict(pairs) => {
            for (key, value) in pairs {
                expression(visit, key);
                expression(visit, value);
            }
        }
        ExpressionKind::Handle { call, fallback } => {
            expression(visit, call);
            if let HandleFallback::Value(value) = fallback {
                expression(visit, value);
            }
        }
        ExpressionKind::Otherwise { call, cases, .. } => {
            expression(visit, call);
            for (_, body) in cases {
                block(visit, body);
            }
        }
        ExpressionKind::ListAdd { variable, value, position } => {
            visit.variable(variable);
            expression(visit, value);
            if let Some((position, _)) = position {
                expression(visit, position);
            }
        }
        ExpressionKind::ListRemove { variable, position, .. } => {
            visit.variable(variable);
            expression(visit, position);
        }
        ExpressionKind::DictRemove { variable, key } => {
            visit.variable(variable);
            expression(visit, key);
        }
    }
    visit.type_id(&mut expression_.type_id);
    visit.expression(expression_);
}

/// trace: D225. Where each argument lent to a `mut` parameter is written, for an editor to mark what a call can
/// change: every call's in the top level and in every procedure, instances aside.
#[must_use]
pub fn lent_places(program: &Program) -> Vec<crate::message::Place> {
    struct Lent<'p> {
        program: &'p Program,
        places: Vec<crate::message::Place>,
    }
    impl Visit for Lent<'_> {
        fn expression(&mut self, expression: &mut Expression) {
            let ExpressionKind::Call { procedure, arguments, .. } = &expression.kind else { return };
            let Some(callee) = self.program.procedure(*procedure) else { return };
            for (argument, &parameter) in arguments.iter().zip(&callee.parameters) {
                if self.program.variable(parameter).is_some_and(|found| found.mutable) {
                    self.places.push(argument.place);
                }
            }
        }
    }
    let mut lent = Lent { program, places: Vec::new() };
    let mut top_level = program.top_level.clone();
    block(&mut lent, &mut top_level);
    for procedure in program.procedures.iter().filter(|procedure| procedure.instance_of.is_none()) {
        let mut body = procedure.body.clone();
        block(&mut lent, &mut body);
    }
    lent.places.sort_by_key(|place| (place.line, place.column));
    lent.places.dedup();
    lent.places
}

/// Whether an expression reads a variable anywhere in it.
pub(super) fn reads_variable(expression_: &Expression, variable: VariableId) -> bool {
    struct Finds {
        variable: VariableId,
        found: bool,
    }
    impl Visit for Finds {
        fn variable(&mut self, read: &mut VariableId) {
            self.found |= *read == self.variable;
        }
    }
    let mut finds = Finds { variable, found: false };
    expression(&mut finds, &mut expression_.clone());
    finds.found
}

/// Puts concrete types in place of a generic procedure's type parameters, and gives each of its own names a new
/// name of the instance's own, leaving the top level's names as they are.
struct Fill<'p> {
    program: &'p mut Program,
    map: Vec<(u32, TypeId)>,
    names: HashMap<VariableId, VariableId>,
    /// The generic procedure's name, for a refusal.
    name: String,
    /// A measuring whose filled-in unit has no fixed size in the unit it's measured in: what's wrong, and why (D246).
    problem: Option<(String, String)>,
}

impl Visit for Fill<'_> {
    fn variable(&mut self, variable: &mut VariableId) {
        if let Some(&renamed) = self.names.get(variable) {
            *variable = renamed;
            return;
        }
        let Some(found) = self.program.variable(*variable).cloned() else { return };
        if found.top_level {
            return;
        }
        let mut copy = found;
        copy.type_id = self.program.types.substitute(copy.type_id, &self.map);
        let renamed = VariableId(u32::try_from(self.program.variables.len()).unwrap_or(u32::MAX));
        self.program.variables.push(copy);
        self.names.insert(*variable, renamed);
        *variable = renamed;
    }

    fn type_id(&mut self, type_id: &mut TypeId) {
        *type_id = self.program.types.substitute(*type_id, &self.map);
    }

    /// trace: D221. A value whose unit is filled in, measured in a named unit: its factor, now the unit is known.
    fn expression(&mut self, expression: &mut Expression) {
        let ExpressionKind::Convert { conversion, value } = &mut expression.kind else { return };
        let Conversion::ScaleLater { from, to, from_int } = conversion else { return };
        let (from, to, from_int) = (**from, **to, *from_int);
        let from = self.program.types.substitute_unit(from, &self.map);
        if let Some(size) = super::units::unit_factor(&self.program.types.unit_groups, from, to) {
            let result = expression.type_id;
            if super::units::is_big(result) && !size.inexact {
                // trace: D244. An exact number is measured as its own `*` and `/` go.
                let value = Expression { type_id: result, ..(**value).clone() };
                *expression = super::units::scaled_exactly(value, size, result, result);
                return;
            }
            *conversion = Conversion::Scale { size: Box::new(size), from_int, to_bin_rat: true };
        } else {
            let types = &self.program.types;
            let who = format!("`{}`", self.name);
            let said = super::units::no_fixed_size(types, from, to, &who).unwrap_or_else(|| {
                let (from_text, to_text) = (types.unit_text(from), types.unit_text(to));
                (
                    format!("{who} can't turn `{from_text}` into `{to_text}`"),
                    "a value is measured in a unit of its own group.".to_owned(),
                )
            });
            self.problem.get_or_insert(said);
        }
    }
}

/// Points each call to a generic procedure at the instance for the types it fills in, making the instance when it's
/// the first such call.
struct Point<'p> {
    program: &'p mut Program,
    instances: &'p mut HashMap<(ProcedureId, Vec<TypeId>), ProcedureId>,
    /// The instances still to look through, each with the call outside every generic procedure that asked for it, where
    /// what it's filled in with is refused (D246).
    waiting: &'p mut Vec<(ProcedureId, Option<Place>)>,
    /// That call, while an instance is looked through.
    asked_from: Option<Place>,
    problem: Option<Message>,
}

impl Visit for Point<'_> {
    fn expression(&mut self, expression: &mut Expression) {
        let ExpressionKind::Call { procedure, types, .. } = &mut expression.kind else { return };
        if types.is_empty() || self.problem.is_some() {
            return;
        }
        let filled: Vec<TypeId> = types.iter().map(|&type_id| self.program.types.settled_copy(type_id)).collect();
        if filled.iter().any(|&type_id| self.program.types.has_parameter(type_id)) {
            // A call inside a generic procedure, made concrete with its instance.
            return;
        }
        // trace: D168. A requirement's method, filled in with a type, is that type's own method.
        if let Some(header) = self.program.procedure(*procedure)
            && header.requirement.is_some()
        {
            let method = header.name.rsplit('.').next().unwrap_or_default().to_owned();
            let owner = filled.first().map(|&owner| self.program.types.written(owner)).unwrap_or_default();
            let full = format!("{owner}.{method}");
            match self
                .program
                .procedures
                .iter()
                .position(|found| found.method && found.requirement.is_none() && found.name == full)
            {
                Some(index) => {
                    *procedure = ProcedureId(u32::try_from(index).unwrap_or(u32::MAX));
                    types.clear();
                }
                None => {
                    self.problem = Some(Message::internal(format!("a type meeting a requirement with no `{full}`")));
                }
            }
            return;
        }
        let key = (*procedure, filled.clone());
        let instance = if let Some(&instance) = self.instances.get(&key) {
            instance
        } else {
            if self.instances.len() >= MOST_INSTANCES {
                self.problem = Some(Message::not_built_yet(
                    expression.place,
                    "a generic procedure filled in with more than 10,000 sets of types isn't",
                ));
                return;
            }
            if filled.iter().any(|&type_id| self.program.types.depth(type_id) > DEEPEST_TYPE) {
                self.problem = Some(Message::not_built_yet(
                    expression.place,
                    "a generic procedure filled in with types nested more than 100 deep, as one calling itself with a list of what it was given, isn't",
                ));
                return;
            }
            let instance = match make_instance(self.program, *procedure, &filled) {
                Ok(instance) => instance,
                Err((what, why)) => {
                    // trace: D246. A unit of no fixed size, as `frames`, filled in where a named unit measures it.
                    let place = self.asked_from.unwrap_or(expression.place);
                    self.problem = Some(Message::refused(place, what).with_why(why));
                    return;
                }
            };
            self.instances.insert(key, instance);
            self.waiting.push((instance, Some(self.asked_from.unwrap_or(expression.place))));
            instance
        };
        *procedure = instance;
        types.clear();
    }
}

/// A copy of a generic procedure with `filled` in place of its type parameters, added to the program, or what makes
/// the call that asks for it wrong, with why (D246).
#[cold]
fn make_instance(
    program: &mut Program,
    generic: ProcedureId,
    filled: &[TypeId],
) -> Result<ProcedureId, (String, String)> {
    let Some(original) = program.procedure(generic).cloned() else { return Ok(generic) };
    let map: Vec<(u32, TypeId)> = original
        .type_parameters
        .iter()
        .zip(filled)
        .filter_map(|(&parameter, &filled)| match program.types.get(parameter) {
            Type::Parameter(number) => Some((*number, filled)),
            _ => None,
        })
        .collect();
    let Procedure {
        name,
        labels,
        labels_any_order,
        mut defaults,
        result,
        can_fail,
        failures,
        can_pause,
        mut body,
        place,
        end_place,
        mut parameters,
        method,
        ..
    } = original;
    let mut fill = Fill { program, map, names: HashMap::new(), name: name.clone(), problem: None };
    for parameter in &mut parameters {
        fill.variable(parameter);
    }
    for default in defaults.iter_mut().flatten() {
        expression(&mut fill, default);
    }
    block(&mut fill, &mut body);
    if let Some(problem) = fill.problem {
        return Err(problem);
    }
    let result = fill.program.types.substitute(result, &fill.map);
    let id = ProcedureId(u32::try_from(fill.program.procedures.len()).unwrap_or(u32::MAX));
    fill.program.procedures.push(Procedure {
        name,
        type_parameters: Vec::new(),
        instance_of: Some(generic),
        method,
        requirement: None,
        parameters,
        labels,
        labels_any_order,
        defaults,
        result,
        can_fail,
        failures,
        can_pause,
        body,
        place,
        end_place,
    });
    Ok(id)
}

/// Puts each unit and type worked out in place of the variable that stood for it, in every type (D218, D222).
struct SettleUnits<'t> {
    types: &'t mut super::types::TypeTable,
}

impl Visit for SettleUnits<'_> {
    fn type_id(&mut self, type_id: &mut TypeId) {
        *type_id = self.types.settled_copy(*type_id);
    }
}

/// trace: D218, D222. Once everything is checked, each type that held a unit or a type still to be worked out holds
/// what was worked out, and each generic record or `one_of` filled in with the same types is the one type.
fn settle_types(program: &mut Program) {
    if !program.types.works_out_units() && !program.types.has_generic_types() {
        return;
    }
    let mut top_level = std::mem::take(&mut program.top_level);
    let mut bodies: Vec<Block> =
        program.procedures.iter_mut().map(|procedure| std::mem::take(&mut procedure.body)).collect();
    let mut settle = SettleUnits { types: &mut program.types };
    block(&mut settle, &mut top_level);
    for body in &mut bodies {
        block(&mut settle, body);
    }
    program.top_level = top_level;
    for (procedure, body) in program.procedures.iter_mut().zip(bodies) {
        procedure.body = body;
        procedure.result = program.types.settled_copy(procedure.result);
    }
    for variable in &mut program.variables {
        variable.type_id = program.types.settled_copy(variable.type_id);
    }
}

/// Finds the calls to generic procedures whose types nothing worked out.
struct Unsettled<'p> {
    program: &'p Program,
    found: Vec<Message>,
    /// The filled-in generic types already refused, each refused once.
    reported: Vec<TypeId>,
}

impl Unsettled<'_> {
    /// trace: D219, D222. A generic record or `one_of` filled in with a type its type parameter doesn't take,
    /// refused once, where it's first made.
    fn filled_in_type(&mut self, type_id: TypeId, place: crate::message::Place) {
        let types = &self.program.types;
        let Some((one_of, generic)) = types.generic_of(type_id) else { return };
        let declared_type = types.template_of(type_id);
        let Some((_, declared)) = types.generic_of(declared_type) else { return };
        if self.reported.contains(&types.resolve(type_id)) {
            return;
        }
        for (&filled, &parameter) in generic.args.iter().zip(&declared.args) {
            let Some(requirement) = types.requirement_of(parameter) else { continue };
            if !types.is_settled(filled) || types.meets_requirement(filled, requirement) {
                continue;
            }
            let name = if one_of { "the `one_of`" } else { "the record" };
            let what = format!(
                "`{}`'s `{}` takes {}, but {name} is filled in with {}",
                types.written(declared_type).split('<').next().unwrap_or_default(),
                types.written(parameter),
                match super::types::unit_limit(requirement) {
                    Some(Some(_)) => format!("a unit of `{}`", types.requirement_name(requirement)),
                    _ => format!("`{}`", types.requirement_name(requirement)),
                },
                types.describe(filled)
            );
            self.reported.push(types.resolve(type_id));
            self.found.push(Message::refused(place, what).with_why(
                "a generic record or `one_of` is filled in only with what each of its type parameters takes.",
            ));
            return;
        }
    }
}

impl Visit for Unsettled<'_> {
    fn expression(&mut self, expression: &mut Expression) {
        self.filled_in_type(expression.type_id, expression.place);
        let ExpressionKind::Call { procedure, types, .. } = &expression.kind else { return };
        let Some(generic) = self.program.procedure(*procedure) else { return };
        for (&filled, &parameter) in types.iter().zip(&generic.type_parameters) {
            // trace: D166, D167. A type parameter's requirement is met by what each call fills it in with.
            if let Some(requirement) = self.program.types.requirement_of(parameter)
                && self.program.types.is_settled(filled)
                && !self.program.types.meets_requirement(filled, requirement)
            {
                let (name, found) = (self.program.types.written(parameter), self.program.types.describe(filled));
                let wanted = self.program.types.requirement_name(requirement).to_owned();
                let unit_limit = super::types::unit_limit(requirement).flatten();
                let (what, why) = if let Some(group) = unit_limit {
                    // trace: D219. A unit group limits what fills in a unit, checked at each call.
                    let units: Vec<String> = self
                        .program
                        .types
                        .unit_groups
                        .get(usize::from(group))
                        .map(|found| found.members.iter().map(|member| format!("`{}`", member.name)).collect())
                        .unwrap_or_default();
                    (
                        format!(
                            "`{}`'s `{name}` must be a unit of `{wanted}`, but this call fills it in with {found}",
                            generic.name
                        ),
                        format!("`<{name}: {wanted}>` takes only `{wanted}`'s units: {}.", units.join(", ")),
                    )
                } else if requirement == super::types::NUMBER {
                    (
                        format!(
                            "`{}`'s `{name}` must be a `Number`, but this call fills it in with {found}",
                            generic.name
                        ),
                        "a `Number` is any number with no unit: a whole number, one written with a point, or an exact one."
                            .to_owned(),
                    )
                } else {
                    (
                        format!(
                            "`{}`'s `{name}` must meet `{wanted}`, but this call fills it in with {found}",
                            generic.name
                        ),
                        "a type meets a requirement by saying so, with `meets { … }` as its first line.".to_owned(),
                    )
                };
                self.found.push(Message::refused(expression.place, what).with_why(why));
                return;
            }
            if !self.program.types.is_settled(filled) {
                let name = self.program.types.written(parameter);
                self.found.push(
                    Message::refused(
                        expression.place,
                        format!("this call can't work out what `{name}` stands for in `{}`", generic.name),
                    )
                    .with_why("a call works its types out from its arguments, or from where its result goes."),
                );
                return;
            }
        }
    }
}

/// trace: D161. Refuses calls to generic procedures whose types nothing works out, then makes an instance of each
/// generic procedure for each set of types it's called with, from the top level and every procedure that isn't
/// generic, and from the instances themselves.
///
/// # Errors
///
/// The refusals, or a stop when there would be too many instances.
pub fn make_instances(program: &mut Program) -> Result<(), Vec<Message>> {
    settle_types(program);
    let generic_procedures = program.procedures.iter().any(|procedure| !procedure.type_parameters.is_empty());
    if !generic_procedures && !program.types.has_generic_types() {
        program.types.settle_rest();
        return Ok(());
    }
    // Every body is looked through for calls whose types are still open, generic ones too.
    let mut top_level = std::mem::take(&mut program.top_level);
    let mut bodies: Vec<Block> =
        program.procedures.iter_mut().map(|procedure| std::mem::take(&mut procedure.body)).collect();
    let mut unsettled = Unsettled { program, found: Vec::new(), reported: Vec::new() };
    block(&mut unsettled, &mut top_level);
    for body in &mut bodies {
        block(&mut unsettled, body);
    }
    let found = unsettled.found;
    for (procedure, body) in program.procedures.iter_mut().zip(bodies) {
        procedure.body = body;
    }
    if !found.is_empty() {
        program.top_level = top_level;
        return Err(found);
    }
    // trace: D239. What nothing ever needed is settled, and each type with it in it is the one type again.
    if program.types.settle_rest() {
        program.top_level = std::mem::take(&mut top_level);
        settle_types(program);
        top_level = std::mem::take(&mut program.top_level);
    }
    if !generic_procedures {
        program.top_level = top_level;
        return Ok(());
    }
    let mut instances = HashMap::new();
    let mut waiting: Vec<(ProcedureId, Option<Place>)> = (0u32..)
        .zip(&program.procedures)
        .filter(|(_, procedure)| procedure.type_parameters.is_empty())
        .map(|(index, _)| (ProcedureId(index), None))
        .collect();
    let mut point =
        Point { program, instances: &mut instances, waiting: &mut waiting, asked_from: None, problem: None };
    block(&mut point, &mut top_level);
    point.program.top_level = top_level;
    while let Some((next, asked_from)) = point.waiting.pop() {
        point.asked_from = asked_from;
        let Some(procedure) = point.program.procedures.get_mut(next.0 as usize) else { continue };
        let mut body = std::mem::take(&mut procedure.body);
        let mut defaults = std::mem::take(&mut procedure.defaults);
        block(&mut point, &mut body);
        for default in defaults.iter_mut().flatten() {
            expression(&mut point, default);
        }
        if let Some(procedure) = point.program.procedures.get_mut(next.0 as usize) {
            procedure.body = body;
            procedure.defaults = defaults;
        }
        if point.problem.is_some() {
            break;
        }
    }
    match point.problem.take() {
        Some(problem) => Err(vec![problem]),
        None => Ok(()),
    }
}
