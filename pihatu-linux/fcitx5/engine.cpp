// Connects libpihatu to Fcitx5: keys in, pre-edit and committed text out.

#include <memory>

#include <fcitx-utils/capabilityflags.h>
#include <fcitx/addonfactory.h>
#include <fcitx/addonmanager.h>
#include <fcitx/inputcontext.h>
#include <fcitx/inputcontextmanager.h>
#include <fcitx/inputcontextproperty.h>
#include <fcitx/inputmethodengine.h>
#include <fcitx/inputpanel.h>
#include <fcitx/instance.h>

#include "pihatu.h"

namespace {

// Every input context has a word of its own in progress.
class Composition final : public fcitx::InputContextProperty {
public:
    // Should creating it fail, every key is reported as unhandled and passes through.
    PihatuEngine *engine() const { return engine_.get(); }

private:
    struct Free {
        void operator()(PihatuEngine *engine) const { pihatu_free(engine); }
    };
    std::unique_ptr<PihatuEngine, Free> engine_{pihatu_new()};
};

// Erases itself from the stack when done.
struct Output : PihatuOutput {
    Output() : PihatuOutput{} {}
    ~Output() { pihatu_output_clear(this); }
    Output(const Output &) = delete;
    Output &operator=(const Output &) = delete;
};

class PihatuInputMethod final : public fcitx::InputMethodEngineV2 {
public:
    explicit PihatuInputMethod(fcitx::Instance *instance) {
        instance->inputContextManager().registerProperty("pihatuComposition", &compositions_);
    }

    void keyEvent(const fcitx::InputMethodEntry &, fcitx::KeyEvent &event) override {
        auto *context = event.inputContext();
        if (context->capabilityFlags().test(fcitx::CapabilityFlag::Password)) {
            forget(context);
            return;
        }
        if (event.isRelease()) {
            return;
        }
        // The raw key, because Fcitx5 normalises Shift away in the other one.
        const auto key = event.rawKey();
        Output out;
        const bool handled =
            pihatu_process_key(engine(context), static_cast<uint32_t>(key.sym()),
                               key.states().toInteger(), &out);
        // Any other key has left the pre-edit as it was.
        if (handled || out.commit[0] != '\0') {
            show(context, out);
        }
        if (handled) {
            event.filterAndAccept();
        }
    }

    void deactivate(const fcitx::InputMethodEntry &, fcitx::InputContextEvent &event) override {
        auto *context = event.inputContext();
        // Fcitx5 has already committed the pre-edit if the focus is what changed, but
        // leaves that to us when the user switches to another input method.
        if (event.type() == fcitx::EventType::InputContextSwitchInputMethod) {
            Output out;
            pihatu_flush(engine(context), &out);
            show(context, out);
        } else {
            forget(context);
        }
    }

    // The application has moved the caret, and has dealt with the pre-edit itself.
    void reset(const fcitx::InputMethodEntry &, fcitx::InputContextEvent &event) override {
        forget(event.inputContext());
    }

private:
    PihatuEngine *engine(fcitx::InputContext *context) {
        return context->propertyFor(&compositions_)->engine();
    }

    void forget(fcitx::InputContext *context) {
        pihatu_reset(engine(context));
        show(context, Output());
    }

    static void show(fcitx::InputContext *context, const PihatuOutput &out) {
        if (out.commit[0] != '\0') {
            context->commitString(out.commit);
        }
        auto &panel = context->inputPanel();
        panel.reset();
        if (out.preedit[0] != '\0') {
            fcitx::Text preedit(out.preedit, fcitx::TextFormatFlag::Underline);
            preedit.setCursor(static_cast<int>(preedit.textLength()));
            // Set even if the application cannot show it: this is what Fcitx5 commits
            // when the focus moves on.
            panel.setClientPreedit(preedit);
            if (!context->capabilityFlags().test(fcitx::CapabilityFlag::Preedit)) {
                panel.setPreedit(preedit);
            }
        }
        context->updatePreedit();
        context->updateUserInterface(fcitx::UserInterfaceComponent::InputPanel);
    }

    fcitx::FactoryFor<Composition> compositions_{
        [](fcitx::InputContext &) { return new Composition; }};
};

class PihatuFactory final : public fcitx::AddonFactory {
    fcitx::AddonInstance *create(fcitx::AddonManager *manager) override {
        return new PihatuInputMethod(manager->instance());
    }
};

} // namespace

FCITX_ADDON_FACTORY(PihatuFactory)
