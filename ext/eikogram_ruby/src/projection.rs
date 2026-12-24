//! The projection contract vocabulary: loss reports and loss entries.

use std::cell::RefCell;

use magnus::prelude::*;
use magnus::{function, method, Error, RArray, RModule, Ruby, Value};

use ::eikogram::{LossEntry as CoreLossEntry, LossReport as CoreLossReport};

use crate::util::{coerce_string, obj_arg, Kw};

/// One recorded loss: a stable machine-readable code and a human-readable
/// detail.
#[derive(Clone)]
#[magnus::wrap(class = "Eikogram::LossEntry", free_immediately, size)]
pub(crate) struct LossEntry {
    pub(crate) inner: CoreLossEntry,
}

impl LossEntry {
    fn new(ruby: &Ruby, args: &[Value]) -> Result<Self, Error> {
        let kw = Kw::new(ruby, args, &["code", "detail"])?;
        Ok(Self {
            inner: CoreLossEntry {
                code: kw.req_string("code")?,
                detail: kw.req_string("detail")?,
            },
        })
    }

    fn code(&self) -> String {
        self.inner.code.clone()
    }

    fn detail(&self) -> String {
        self.inner.detail.clone()
    }
}

/// The report a projection carries: empty when faithful, one entry per loss
/// when loud.
#[magnus::wrap(class = "Eikogram::LossReport", free_immediately, size)]
pub(crate) struct LossReport {
    inner: RefCell<CoreLossReport>,
}

impl LossReport {
    fn faithful() -> Self {
        Self::wrap(CoreLossReport::faithful())
    }

    fn loss(ruby: &Ruby, code: Value, detail: Value) -> Result<Self, Error> {
        let code = coerce_string(ruby, code, "code")?;
        let detail = coerce_string(ruby, detail, "detail")?;
        Ok(Self::wrap(CoreLossReport::loss(code, detail)))
    }

    fn new(ruby: &Ruby, args: &[Value]) -> Result<Self, Error> {
        let kw = Kw::new(ruby, args, &["entries"])?;
        let mut report = CoreLossReport::faithful();
        if let Some(value) = kw.get("entries") {
            let array = crate::util::array_arg(ruby, value, "entries")?;
            for index in 0..array.len() {
                let item: Value = array.entry(index as isize)?;
                let entry = obj_arg::<LossEntry>(ruby, item, "entries", "LossEntry")?;
                report.push(entry.inner.code.clone(), entry.inner.detail.clone());
            }
        }
        Ok(Self::wrap(report))
    }

    fn wrap(inner: CoreLossReport) -> Self {
        Self {
            inner: RefCell::new(inner),
        }
    }

    fn faithful_p(&self) -> bool {
        self.inner.borrow().is_faithful()
    }

    fn entries(ruby: &Ruby, rb_self: &LossReport) -> Result<RArray, Error> {
        let inner = rb_self.inner.borrow();
        let array = ruby.ary_new_capa(inner.entries().len());
        for entry in inner.entries() {
            array.push(LossEntry {
                inner: entry.clone(),
            })?;
        }
        Ok(array)
    }

    fn push(ruby: &Ruby, rb_self: &LossReport, code: Value, detail: Value) -> Result<(), Error> {
        let code = coerce_string(ruby, code, "code")?;
        let detail = coerce_string(ruby, detail, "detail")?;
        rb_self.inner.borrow_mut().push(code, detail);
        Ok(())
    }

    fn merge(ruby: &Ruby, rb_self: &LossReport, value: Value) -> Result<(), Error> {
        let other = obj_arg::<LossReport>(ruby, value, "other", "LossReport")?;
        let merged = other.inner.borrow().clone();
        rb_self.inner.borrow_mut().merge(merged);
        Ok(())
    }

    fn to_s(rb_self: &LossReport) -> String {
        rb_self.inner.borrow().to_string()
    }
}

// ---------------------------------------------------------------------------
// Registration
// ---------------------------------------------------------------------------

pub(crate) fn define(ruby: &Ruby, module: RModule) -> Result<(), Error> {
    let loss_entry = module.define_class("LossEntry", ruby.class_object())?;
    loss_entry.define_singleton_method("new", function!(LossEntry::new, -1))?;
    loss_entry.define_method("code", method!(LossEntry::code, 0))?;
    loss_entry.define_method("detail", method!(LossEntry::detail, 0))?;

    let loss_report = module.define_class("LossReport", ruby.class_object())?;
    loss_report.define_singleton_method("faithful", function!(LossReport::faithful, 0))?;
    loss_report.define_singleton_method("loss", function!(LossReport::loss, 2))?;
    loss_report.define_singleton_method("new", function!(LossReport::new, -1))?;
    loss_report.define_method("faithful?", method!(LossReport::faithful_p, 0))?;
    loss_report.define_method("entries", method!(LossReport::entries, 0))?;
    loss_report.define_method("push", method!(LossReport::push, 2))?;
    loss_report.define_method("merge", method!(LossReport::merge, 1))?;
    loss_report.define_method("to_s", method!(LossReport::to_s, 0))?;

    Ok(())
}
