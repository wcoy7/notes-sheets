# Omabinder: build, test and install for this user (no sudo).
#
#   make              release build
#   make test         run the test suite
#   make install      install into ~/.local (binary, launcher entry, icon)
#   make uninstall    remove those files; your sheets and settings are kept
#
# Variables: PREFIX (default ~/.local), FEATURES (e.g. FEATURES=odbc).

PREFIX   ?= $(HOME)/.local
BINDIR   ?= $(PREFIX)/bin
DATADIR  ?= $(PREFIX)/share
FEATURES ?=

CARGO_FLAGS := --release --locked $(if $(FEATURES),--features $(FEATURES))
BIN := target/release/omabinder

.PHONY: all build test install uninstall clean

all: build

build:
	cargo build $(CARGO_FLAGS)

test:
	cargo test $(CARGO_FLAGS)

install: build
	install -Dm755 $(BIN) $(DESTDIR)$(BINDIR)/omabinder
	install -Dm644 share/omabinder.png $(DESTDIR)$(DATADIR)/icons/hicolor/512x512/apps/omabinder.png
	install -d $(DESTDIR)$(DATADIR)/applications
	sed 's|^Exec=omabinder$$|Exec=$(BINDIR)/omabinder|; s|^TryExec=omabinder$$|TryExec=$(BINDIR)/omabinder|' \
		share/omabinder.desktop > $(DESTDIR)$(DATADIR)/applications/omabinder.desktop
	-update-desktop-database -q $(DESTDIR)$(DATADIR)/applications 2>/dev/null
	-gtk-update-icon-cache -q -t $(DESTDIR)$(DATADIR)/icons/hicolor 2>/dev/null

uninstall:
	rm -f $(DESTDIR)$(BINDIR)/omabinder
	rm -f $(DESTDIR)$(DATADIR)/applications/omabinder.desktop
	rm -f $(DESTDIR)$(DATADIR)/icons/hicolor/512x512/apps/omabinder.png
	-update-desktop-database -q $(DESTDIR)$(DATADIR)/applications 2>/dev/null

clean:
	cargo clean
