use std::cell::{Cell, RefCell};
use std::mem::ManuallyDrop;

use pihatu_core::{Disposition, Engine, MAX_KEYS, Repaya};
use pihatu_settings::keys::Printed;
use windows::Win32::Foundation::{E_UNEXPECTED, LPARAM, WPARAM};
use windows::Win32::System::Com::{CLSCTX_INPROC_SERVER, CoCreateInstance};
use windows::Win32::System::Variant::VARIANT;
use windows::Win32::UI::TextServices::*;
use windows::core::{BOOL, GUID, IUnknown, IUnknownImpl, Interface, Ref, Result, implement};
use zeroize::Zeroizing;

use crate::edit_session::{edit_now, edit_soon};
use crate::keyboard::{self, Pressed};
use crate::protection::{is_off_limits, selection};
use crate::thread_bound::ThreadBound;
use crate::{KeepLoaded, display_attribute, guard};

/// Tests choose for themselves, so that they neither see nor change the user's settings.
#[cfg(test)]
use crate::tests::chosen_repaya;

#[cfg(not(test))]
fn chosen_repaya() -> Repaya {
    // There is nobody to tell about an error here, and the default is a fine answer.
    pihatu_settings::keyboard::repaya().unwrap_or_default()
}

/// The input method itself. TSF creates one per UI thread of an application.
///
/// The document always shows the engine's pre-edit text as a TSF composition. Ending the
/// composition is therefore all it takes to commit: the text is already in place.
#[implement(
    ITfTextInputProcessorEx,
    ITfKeyEventSink,
    ITfThreadMgrEventSink,
    ITfCompositionSink,
    ITfTextEditSink,
    ITfDisplayAttributeProvider,
    Agile = false
)]
pub(crate) struct TextService {
    state: ThreadBound<State>,
    _keep_loaded: KeepLoaded,
}

/// Applications may call back into the service from within any call the service makes to
/// them. So no `RefCell` here may stay borrowed across a COM call, `Release` included.
struct State {
    engine: RefCell<Engine>,
    printed: Cell<Printed>,
    activation: RefCell<Option<Activation>>,
    composition: RefCell<Option<Composition>>,
}

/// What becomes of a key press.
enum Verdict {
    /// Pihatu acts on it, and the application does not see it.
    Take,
    /// It ends the word, and goes to the application.
    Finish,
    /// It goes to the application.
    Leave,
}

#[derive(Clone)]
struct Activation {
    thread_manager: ITfThreadMgr,
    client_id: u32,
    /// Subscription to `ITfThreadMgrEventSink`.
    focus_events: u32,
    /// What TSF calls the composition underline, if it could be registered.
    underline: Option<u32>,
}

#[derive(Clone)]
struct Composition {
    handle: ITfComposition,
    context: ITfContext,
    /// Subscription to `ITfTextEditSink`.
    edit_events: Option<u32>,
}

impl TextService {
    pub(crate) fn new() -> Self {
        Self {
            state: ThreadBound::new(State {
                engine: RefCell::new(Engine::new(Repaya::default())),
                printed: Cell::new(Printed::find()),
                activation: RefCell::new(None),
                composition: RefCell::new(None),
            }),
            _keep_loaded: KeepLoaded::new(),
        }
    }
}

impl State {
    fn activation(&self) -> Option<Activation> {
        self.activation.borrow().clone()
    }

    fn composition(&self) -> Option<Composition> {
        self.composition.borrow().clone()
    }

    fn take_composition(&self) -> Option<Composition> {
        self.composition.borrow_mut().take()
    }

    /// Picks up what the user has chosen, in Studio and among the keyboards of Windows. Only at moments when nobody is
    /// waiting for a key: keystrokes never touch the registry.
    fn load_settings(&self) {
        let repaya = chosen_repaya();
        self.engine.borrow_mut().set_repaya(repaya);
        self.printed.set(Printed::find());
    }

    /// Commits what is being composed, from outside an edit session.
    ///
    /// Always leaves the service ready for the next word. All that can go wrong is that the
    /// document is no longer there to be told, and then there is nothing left to do for it.
    fn finish(&self) {
        self.engine.borrow_mut().reset();
        let (Some(composition), Some(activation)) = (self.take_composition(), self.activation())
        else {
            return;
        };
        let context = composition.context.clone();
        let _ = edit_soon(&context, activation.client_id, move |cookie| {
            composition.end(cookie)
        });
    }
}

impl Composition {
    fn end(&self, cookie: u32) -> Result<()> {
        self.let_go(cookie);
        // SAFETY: the composition is live and `cookie` is a write lock on its context.
        unsafe { self.handle.EndComposition(cookie) }
    }

    /// Removes the underline and stops listening. Neither failing is worth reporting: the
    /// text is what matters, and it stays.
    fn let_go(&self, cookie: u32) {
        // SAFETY: the interfaces are live and `cookie` is a write lock on `context`.
        unsafe {
            if let (Ok(property), Ok(range)) = (
                self.context.GetProperty(&GUID_PROP_ATTRIBUTE),
                self.handle.GetRange(),
            ) {
                let _ = property.Clear(cookie, &range);
            }
            if let (Some(id), Ok(source)) = (self.edit_events, self.context.cast::<ITfSource>()) {
                let _ = source.UnadviseSink(id);
            }
        }
    }
}

impl TextService_Impl {
    fn activate(&self, thread_manager: &ITfThreadMgr, client_id: u32) -> Result<()> {
        self.start(thread_manager, client_id)?;
        // SAFETY: the interfaces are live, and `client_id` is the one TSF gave us.
        unsafe {
            thread_manager
                .cast::<ITfKeystrokeMgr>()
                .and_then(|keystrokes| {
                    keystrokes.AdviseKeyEventSink(
                        client_id,
                        &self.to_interface::<ITfKeyEventSink>(),
                        true,
                    )
                })
        }
        .inspect_err(|_| {
            let _ = self.stop();
        })
    }

    /// All of `activate` except for subscribing to key events, which TSF permits only to
    /// registered text services. Tests, which are not registered, start here.
    pub(crate) fn start(&self, thread_manager: &ITfThreadMgr, client_id: u32) -> Result<()> {
        let state = self.state.get()?;
        state.load_settings();
        // SAFETY: the interfaces are live.
        unsafe {
            let focus_events = thread_manager.cast::<ITfSource>()?.AdviseSink(
                &ITfThreadMgrEventSink::IID,
                &self.to_interface::<ITfThreadMgrEventSink>(),
            )?;
            // Without the atom there is no underline, but typing still works.
            let underline = CoCreateInstance(
                &CLSID_TF_CategoryMgr,
                None::<&IUnknown>,
                CLSCTX_INPROC_SERVER,
            )
            .and_then(|categories: ITfCategoryMgr| {
                categories.RegisterGUID(&display_attribute::COMPOSING)
            })
            .ok();
            state.activation.replace(Some(Activation {
                thread_manager: thread_manager.clone(),
                client_id,
                focus_events,
                underline,
            }));
        }
        Ok(())
    }

    /// Undoes `start`, committing what is being composed.
    pub(crate) fn stop(&self) -> Result<()> {
        let state = self.state.get()?;
        state.finish();
        let Some(activation) = state.activation.borrow_mut().take() else {
            return Ok(());
        };
        // SAFETY: the interfaces are live, and the subscription is the one `start` made.
        unsafe {
            activation
                .thread_manager
                .cast::<ITfSource>()?
                .UnadviseSink(activation.focus_events)
        }
    }

    /// What to do with a key press in `context`. Has no side effects.
    fn judge(&self, context: &ITfContext, pressed: Pressed) -> Result<Verdict> {
        let state = self.state.get()?;
        let Some(activation) = state.activation() else {
            return Ok(Verdict::Leave);
        };
        let disposition = state
            .engine
            .borrow()
            .disposition(pressed.key, pressed.modifiers);
        if disposition != Disposition::Compose && pressed.instead.is_none() {
            return Ok(match disposition {
                Disposition::Ignore => Verdict::Leave,
                _ => Verdict::Finish,
            });
        }
        // Asked about every such key, since a field can turn into a password field at any time
        // (think of "show password" buttons).
        if is_off_limits(&activation.thread_manager, context, activation.client_id) {
            Ok(Verdict::Finish)
        } else {
            Ok(Verdict::Take)
        }
    }

    /// Handles a key press and returns whether the application should not see it.
    ///
    /// TSF asks before it tells (`testing`), and applications skip the telling when the
    /// answer was no. So a key that ends the composition has to do so when asked.
    fn key_down(
        &self,
        context: Ref<ITfContext>,
        key: WPARAM,
        details: LPARAM,
        testing: bool,
    ) -> Result<bool> {
        let state = self.state.get()?;
        let Some(context) = context.as_ref() else {
            return Ok(false);
        };
        if state.composition().is_some_and(|c| c.context != *context) {
            state.finish();
        }
        let pressed = keyboard::read_key(key, details, state.printed.get());
        match self.judge(context, pressed)? {
            Verdict::Leave => Ok(false),
            Verdict::Finish => {
                state.finish();
                Ok(false)
            }
            Verdict::Take if testing => Ok(true),
            Verdict::Take => {
                let client_id = state.activation().ok_or(E_UNEXPECTED)?.client_id;
                let (service, document) = (self.to_object(), context.clone());
                edit_now(context, client_id, TF_ES_READWRITE, move |cookie| {
                    service.compose(cookie, &document, pressed)
                })
                // The document could not be changed. Give the key back rather than eat it.
                .or_else(|_| {
                    state.finish();
                    Ok(false)
                })
            }
        }
    }

    /// Feeds a key to the engine and brings the document up to date.
    fn compose(&self, cookie: u32, context: &ITfContext, pressed: Pressed) -> Result<bool> {
        let state = self.state.get()?;
        let (handled, mut commit, preedit) = {
            let mut engine = state.engine.borrow_mut();
            let outcome = engine.process_key(pressed.key, pressed.modifiers);
            (
                outcome.handled(),
                Utf16Text::new(outcome.commit()),
                Utf16Text::new(outcome.preedit()),
            )
        };
        // Goes in together with the word it ends, as one more character of the composition.
        // Applications that know nothing of TSF only take text that way.
        if let Some(c) = pressed.instead {
            commit.push(c);
        }
        if !commit.as_slice().is_empty() {
            self.show(cookie, context, &commit)?;
            self.end_composition(cookie)?;
        }
        if handled {
            self.show(cookie, context, &preedit)?;
            if preedit.as_slice().is_empty() {
                self.end_composition(cookie)?;
            }
        }
        Ok(true)
    }

    /// Replaces the composition's text, starting a composition at the caret if need be.
    fn show(&self, cookie: u32, context: &ITfContext, text: &Utf16Text) -> Result<()> {
        let state = self.state.get()?;
        let composition = match state.composition() {
            Some(composition) => composition,
            None => self.start_composition(cookie, context)?,
        };
        let underline = state
            .activation()
            .and_then(|activation| activation.underline);
        // SAFETY: the interfaces are live and `cookie` is a write lock on `context`.
        unsafe {
            let range = composition.handle.GetRange()?;
            range.SetText(cookie, 0, text.as_slice())?;

            if let Some(atom) = underline {
                let _ = context
                    .GetProperty(&GUID_PROP_ATTRIBUTE)
                    .and_then(|property| {
                        property.SetValue(cookie, &range, &VARIANT::from(atom as i32))
                    });
            }

            let caret = range.Clone()?;
            caret.Collapse(cookie, TF_ANCHOR_END)?;
            let mut selection = TF_SELECTION {
                range: ManuallyDrop::new(Some(caret)),
                style: TF_SELECTIONSTYLE {
                    ase: TF_AE_END,
                    fInterimChar: false.into(),
                },
            };
            let result = context.SetSelection(cookie, std::slice::from_ref(&selection));
            ManuallyDrop::drop(&mut selection.range);
            result
        }
    }

    fn start_composition(&self, cookie: u32, context: &ITfContext) -> Result<Composition> {
        let state = self.state.get()?;
        // SAFETY: the interfaces are live and `cookie` is a write lock on `context`.
        let composition = unsafe {
            let caret = context
                .cast::<ITfInsertAtSelection>()?
                .InsertTextAtSelection(cookie, TF_IAS_QUERYONLY, &[])?;
            let handle = context.cast::<ITfContextComposition>()?.StartComposition(
                cookie,
                &caret,
                &self.to_interface::<ITfCompositionSink>(),
            )?;
            let edit_events = context
                .cast::<ITfSource>()
                .and_then(|source| {
                    source.AdviseSink(
                        &ITfTextEditSink::IID,
                        &self.to_interface::<ITfTextEditSink>(),
                    )
                })
                .ok();
            Composition {
                handle,
                context: context.clone(),
                edit_events,
            }
        };
        state.composition.replace(Some(composition.clone()));
        Ok(composition)
    }

    /// Ends the composition from within an edit session. The engine is left alone: it may
    /// already hold the start of the next one.
    fn end_composition(&self, cookie: u32) -> Result<()> {
        match self.state.get()?.take_composition() {
            Some(composition) => composition.end(cookie),
            None => Ok(()),
        }
    }
}

impl ITfTextInputProcessor_Impl for TextService_Impl {
    fn Activate(&self, thread_manager: Ref<ITfThreadMgr>, client_id: u32) -> Result<()> {
        self.ActivateEx(thread_manager, client_id, 0)
    }

    fn Deactivate(&self) -> Result<()> {
        guard(|| {
            let Some(activation) = self.state.get()?.activation() else {
                return Ok(());
            };
            // SAFETY: the interfaces are live, and the subscription is the one `activate`
            // made.
            let unsubscribed = unsafe {
                activation
                    .thread_manager
                    .cast::<ITfKeystrokeMgr>()
                    .and_then(|keystrokes| keystrokes.UnadviseKeyEventSink(activation.client_id))
            };
            self.stop().and(unsubscribed)
        })
    }
}

impl ITfTextInputProcessorEx_Impl for TextService_Impl {
    fn ActivateEx(
        &self,
        thread_manager: Ref<ITfThreadMgr>,
        client_id: u32,
        flags: u32,
    ) -> Result<()> {
        guard(|| {
            // On the secure desktop (UAC, sign-in), do not even listen for keys.
            if flags & TF_TMAE_SECUREMODE != 0 {
                return Ok(());
            }
            self.activate(thread_manager.ok()?, client_id)
        })
    }
}

impl ITfKeyEventSink_Impl for TextService_Impl {
    fn OnSetFocus(&self, foreground: BOOL) -> Result<()> {
        guard(|| {
            if !foreground.as_bool() {
                self.state.get()?.finish();
            }
            Ok(())
        })
    }

    fn OnTestKeyDown(
        &self,
        context: Ref<ITfContext>,
        key: WPARAM,
        details: LPARAM,
    ) -> Result<BOOL> {
        guard(|| self.key_down(context, key, details, true).map(BOOL::from))
    }

    fn OnKeyDown(&self, context: Ref<ITfContext>, key: WPARAM, details: LPARAM) -> Result<BOOL> {
        guard(|| self.key_down(context, key, details, false).map(BOOL::from))
    }

    fn OnTestKeyUp(&self, _: Ref<ITfContext>, _: WPARAM, _: LPARAM) -> Result<BOOL> {
        Ok(false.into())
    }

    fn OnKeyUp(&self, _: Ref<ITfContext>, _: WPARAM, _: LPARAM) -> Result<BOOL> {
        Ok(false.into())
    }

    fn OnPreservedKey(&self, _: Ref<ITfContext>, _: *const GUID) -> Result<BOOL> {
        Ok(false.into())
    }
}

impl ITfThreadMgrEventSink_Impl for TextService_Impl {
    fn OnSetFocus(&self, _to: Ref<ITfDocumentMgr>, _from: Ref<ITfDocumentMgr>) -> Result<()> {
        guard(|| {
            let state = self.state.get()?;
            state.finish();
            state.load_settings();
            Ok(())
        })
    }

    fn OnInitDocumentMgr(&self, _: Ref<ITfDocumentMgr>) -> Result<()> {
        Ok(())
    }

    fn OnUninitDocumentMgr(&self, _: Ref<ITfDocumentMgr>) -> Result<()> {
        Ok(())
    }

    fn OnPushContext(&self, _: Ref<ITfContext>) -> Result<()> {
        Ok(())
    }

    /// The application is closing a document, perhaps in the middle of a word.
    fn OnPopContext(&self, closing: Ref<ITfContext>) -> Result<()> {
        guard(|| {
            let state = self.state.get()?;
            if state.composition().map(|c| c.context).as_ref() == closing.as_ref() {
                state.finish();
            }
            Ok(())
        })
    }
}

impl ITfCompositionSink_Impl for TextService_Impl {
    /// The application ended the composition itself, as most do on a mouse click.
    fn OnCompositionTerminated(&self, cookie: u32, ended: Ref<ITfComposition>) -> Result<()> {
        guard(|| {
            let state = self.state.get()?;
            let ours = match (state.composition(), ended.as_ref()) {
                (Some(ours), Some(ended)) => {
                    ours.handle.cast::<IUnknown>()? == ended.cast::<IUnknown>()?
                }
                _ => false,
            };
            if ours {
                state.engine.borrow_mut().reset();
                if let Some(composition) = state.take_composition() {
                    composition.let_go(cookie);
                }
            }
            Ok(())
        })
    }
}

impl ITfTextEditSink_Impl for TextService_Impl {
    /// Commits when the caret leaves the composition, for applications that do not end it
    /// themselves. A caret that moves *within* the composition is tolerated, because some
    /// applications report one after every change to the text.
    fn OnEndEdit(
        &self,
        context: Ref<ITfContext>,
        cookie: u32,
        changes: Ref<ITfEditRecord>,
    ) -> Result<()> {
        guard(|| {
            let state = self.state.get()?;
            let (Some(context), Some(changes)) = (context.as_ref(), changes.as_ref()) else {
                return Ok(());
            };
            let Some(composition) = state.composition() else {
                return Ok(());
            };
            // SAFETY: the interfaces are live and `cookie` is a read lock on `context`.
            let inside = unsafe {
                if !changes.GetSelectionStatus()?.as_bool() {
                    return Ok(());
                }
                let selection = selection(context, cookie)?;
                let composed = composition.handle.GetRange()?;
                selection.CompareStart(cookie, &composed, TF_ANCHOR_START)? >= 0
                    && selection.CompareEnd(cookie, &composed, TF_ANCHOR_END)? <= 0
            };
            if !inside {
                state.finish();
            }
            Ok(())
        })
    }
}

impl ITfDisplayAttributeProvider_Impl for TextService_Impl {
    fn EnumDisplayAttributeInfo(&self) -> Result<IEnumTfDisplayAttributeInfo> {
        Ok(display_attribute::all())
    }

    fn GetDisplayAttributeInfo(&self, guid: *const GUID) -> Result<ITfDisplayAttributeInfo> {
        // SAFETY: NULL or valid by COM's rules.
        let guid = unsafe { guid.as_ref() }.ok_or(E_UNEXPECTED)?;
        display_attribute::find(guid)
    }
}

/// UTF-16 on the stack, erased when dropped. Each keystroke makes at most three characters,
/// all of them in the Basic Multilingual Plane, and one more may end the word.
const MAX_UNITS: usize = MAX_KEYS * 3 + 1;

struct Utf16Text {
    units: Zeroizing<[u16; MAX_UNITS]>,
    len: usize,
}

impl Utf16Text {
    fn new(text: &str) -> Self {
        let mut units = Zeroizing::new([0; MAX_UNITS]);
        let mut len = 0;
        for (slot, unit) in units.iter_mut().zip(text.encode_utf16()) {
            *slot = unit;
            len += 1;
        }
        Self { units, len }
    }

    fn push(&mut self, c: char) {
        let mut buffer = [0; 2];
        for &unit in c.encode_utf16(&mut buffer).iter() {
            if let Some(slot) = self.units.get_mut(self.len) {
                *slot = unit;
                self.len += 1;
            }
        }
    }

    fn as_slice(&self) -> &[u16] {
        &self.units[..self.len]
    }
}
