# OmaNotes: build, test and install for this user (no sudo).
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
BIN := target/release/omanotes

.PHONY: all build test install uninstall clean

all: build

build:
	cargo build $(CARGO_FLAGS)

test:
	cargo test $(CARGO_FLAGS)

install: build
	install -Dm755 $(BIN) $(DESTDIR)$(BINDIR)/omanotes
	install -Dm644 share/omanotes.png $(DESTDIR)$(DATADIR)/icons/hicolor/512x512/apps/omanotes.png
	install -d $(DESTDIR)$(DATADIR)/applications
	sed 's|^Exec=omanotes$$|Exec=$(BINDIR)/omanotes|; s|^TryExec=omanotes$$|TryExec=$(BINDIR)/omanotes|' \
		share/omanotes.desktop > $(DESTDIR)$(DATADIR)/applications/omanotes.desktop
	-update-desktop-database -q $(DESTDIR)$(DATADIR)/applications 2>/dev/null
	-gtk-update-icon-cache -q -t $(DESTDIR)$(DATADIR)/icons/hicolor 2>/dev/null

uninstall:
	rm -f $(DESTDIR)$(BINDIR)/omanotes
	rm -f $(DESTDIR)$(DATADIR)/applications/omanotes.desktop
	rm -f $(DESTDIR)$(DATADIR)/icons/hicolor/512x512/apps/omanotes.png
	-update-desktop-database -q $(DESTDIR)$(DATADIR)/applications 2>/dev/null

clean:
	cargo clean
