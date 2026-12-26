// Connects libpihatu to IBus: keys in, pre-edit and committed text out.
//
// The pre-edit is always shown in IBUS_ENGINE_PREEDIT_COMMIT mode. That makes IBus itself
// commit it when the text field loses focus, is reset (as on a mouse click) or switches to
// another engine. On those occasions the engine must therefore only forget the word;
// committing it here as well would insert it twice.

#include <ibus.h>
#include <sys/prctl.h>

#include "pihatu.h"

typedef struct {
    IBusEngine parent;
    PihatuEngine *pihatu;
    // The focused field holds a password or PIN.
    gboolean secret;
} PihatuIBusEngine;

typedef struct {
    IBusEngineClass parent;
} PihatuIBusEngineClass;

G_DEFINE_TYPE(PihatuIBusEngine, pihatu_ibus_engine, IBUS_TYPE_ENGINE)

#define PIHATU(object) ((PihatuIBusEngine *)(object))
#define PARENT IBUS_ENGINE_CLASS(pihatu_ibus_engine_parent_class)

static void show_preedit(IBusEngine *engine, const PihatuOutput *out) {
    IBusText *text = ibus_text_new_from_string(out->preedit);
    ibus_text_append_attribute(text, IBUS_ATTR_TYPE_UNDERLINE, IBUS_ATTR_UNDERLINE_SINGLE, 0,
                               (gint)out->preedit_chars);
    ibus_engine_update_preedit_text_with_mode(engine, text, out->preedit_chars,
                                              out->preedit_chars > 0,
                                              IBUS_ENGINE_PREEDIT_COMMIT);
}

static gboolean process_key_event(IBusEngine *engine, guint keyval, guint keycode, guint state) {
    PihatuIBusEngine *self = PIHATU(engine);
    if (self->secret) {
        return FALSE;
    }
    PihatuOutput out;
    gboolean handled = pihatu_process_key(self->pihatu, keyval, state, &out);
    if (out.commit[0] != '\0') {
        ibus_engine_commit_text(engine, ibus_text_new_from_string(out.commit));
    }
    // Any other key has left the pre-edit as it was.
    if (handled || out.commit[0] != '\0') {
        show_preedit(engine, &out);
    }
    pihatu_output_clear(&out);
    return handled;
}

static void focus_out(IBusEngine *engine) {
    pihatu_reset(PIHATU(engine)->pihatu);
    PARENT->focus_out(engine);
}

static void reset(IBusEngine *engine) {
    pihatu_reset(PIHATU(engine)->pihatu);
    PARENT->reset(engine);
}

static void disable(IBusEngine *engine) {
    pihatu_reset(PIHATU(engine)->pihatu);
    PARENT->disable(engine);
}

static void set_content_type(IBusEngine *engine, guint purpose, guint hints) {
    PihatuIBusEngine *self = PIHATU(engine);
    self->secret = purpose == IBUS_INPUT_PURPOSE_PASSWORD || purpose == IBUS_INPUT_PURPOSE_PIN;
    if (self->secret) {
        pihatu_reset(self->pihatu);
        ibus_engine_hide_preedit_text(engine);
    }
    PARENT->set_content_type(engine, purpose, hints);
}

static void destroy(IBusObject *object) {
    PihatuIBusEngine *self = PIHATU(object);
    pihatu_free(self->pihatu);
    self->pihatu = NULL; // may be called more than once
    IBUS_OBJECT_CLASS(pihatu_ibus_engine_parent_class)->destroy(object);
}

static void pihatu_ibus_engine_init(PihatuIBusEngine *self) {
    // Should this fail, every key is reported as unhandled and typing goes on in English.
    self->pihatu = pihatu_new();
}

static void pihatu_ibus_engine_class_init(PihatuIBusEngineClass *class) {
    IBusEngineClass *engine = IBUS_ENGINE_CLASS(class);
    engine->process_key_event = process_key_event;
    engine->focus_out = focus_out;
    engine->reset = reset;
    engine->disable = disable;
    engine->set_content_type = set_content_type;
    IBUS_OBJECT_CLASS(class)->destroy = destroy;
}

static void on_disconnected(IBusBus *bus, gpointer data) {
    ibus_quit();
}

int pihatu_ibus_main(void) {
    // What is being typed is in this process's memory. No core dumps, no debuggers.
    prctl(PR_SET_DUMPABLE, 0);

    ibus_init();
    IBusBus *bus = g_object_ref_sink(ibus_bus_new());
    if (!ibus_bus_is_connected(bus)) {
        g_printerr("ibus-engine-pihatu: IBus is not running\n");
        g_object_unref(bus);
        return 1;
    }
    g_signal_connect(bus, "disconnected", G_CALLBACK(on_disconnected), NULL);

    IBusFactory *factory = g_object_ref_sink(ibus_factory_new(ibus_bus_get_connection(bus)));
    ibus_factory_add_engine(factory, "pihatu", pihatu_ibus_engine_get_type());
    ibus_bus_request_name(bus, "org.freedesktop.IBus.Pihatu", 0);
    ibus_main();

    g_object_unref(factory);
    g_object_unref(bus);
    return 0;
}
