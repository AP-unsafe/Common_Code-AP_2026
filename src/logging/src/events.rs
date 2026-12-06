//! Events that are not protocol messages.

use std::fmt::Display;

use crate::target::with_target;
use crate::{Dir, Fields, LogContext};

/// A bug in the component that is logging.
pub fn error(ctx: LogContext, fields: Fields, what: impl Display) {
    let Fields {
        action,
        other_ship,
        cell,
        rejection,
        reason,
        island,
        response,add err
    } = fields;
    with_target!(
        ctx.source,
        error!(
            round = ctx.round,
            ship = ctx.ship.map(|ship| ship.0),
            dir = ctx.dir.map(Dir::as_str),
            action,
            other_ship,
            cell_q = cell.map(|(q, _)| q),
            cell_r = cell.map(|(_, r)| r),
            rejection,
            reason,
            island,
            response,
            "{what}"
        )
    );
}

/// Another component misbehaved and the game goes on.
pub fn warn(ctx: LogContext, fields: Fields, what: impl Display) {
    let Fields {
        action,
        other_ship,
        cell,
        rejection,
        reason,
        island,
        response,
    } = fields;
    with_target!(
        ctx.source,
        warn!(
            round = ctx.round,
            ship = ctx.ship.map(|ship| ship.0),
            dir = ctx.dir.map(Dir::as_str),
            action,
            other_ship,
            cell_q = cell.map(|(q, _)| q),
            cell_r = cell.map(|(_, r)| r),
            rejection,
            reason,
            island,
            response,
            "{what}"
        )
    );
}

/// The story of the game.
pub fn info(ctx: LogContext, fields: Fields, what: impl Display) {
    let Fields {
        action,
        other_ship,
        cell,
        rejection,
        reason,
        island,
        response,
    } = fields;
    with_target!(
        ctx.source,
        info!(
            round = ctx.round,
            ship = ctx.ship.map(|ship| ship.0),
            dir = ctx.dir.map(Dir::as_str),
            action,
            other_ship,
            cell_q = cell.map(|(q, _)| q),
            cell_r = cell.map(|(_, r)| r),
            rejection,
            reason,
            island,
            response,
            "{what}"
        )
    );
}

/// Internals of a component.
pub fn trace(ctx: LogContext, fields: Fields, what: impl Display) {
    let Fields {
        action,
        other_ship,
        cell,
        rejection,
        reason,
        island,
        response,
    } = fields;
    with_target!(
        ctx.source,
        trace!(
            round = ctx.round,
            ship = ctx.ship.map(|ship| ship.0),
            dir = ctx.dir.map(Dir::as_str),
            action,
            other_ship,
            cell_q = cell.map(|(q, _)| q),
            cell_r = cell.map(|(_, r)| r),
            rejection,
            reason,
            island,
            response,
            "{what}"
        )
    );
}
