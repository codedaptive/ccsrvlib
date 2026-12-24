CARGO ?= cargo
GROUP ?= unit
TING_DIR = $(CURDIR)/.ccting
.PHONY: check test-one test clippy clean tingclean

TEST_GROUP = $(or $(filter unit integration all,$(CLASS)),$(strip $(CODETEAM_TEST_GROUP)),$(strip $(GROUP)),unit)

check:
	$(CARGO) check --offline --workspace --all-targets

define group_sel
case "$(TEST_GROUP)" in unit) sel="--lib" ;; integration) sel="--test *" ;; all) sel="" ;; \
  *) echo "$(1): group must be unit, integration or all, got $(TEST_GROUP)"; exit 2 ;; esac
endef

define run_counted
out=$$($(1) 2>&1); rc=$$?; printf '%s\n' "$$out"; \
[ $$rc -eq 0 ] || exit $$rc; \
n=$$(printf '%s\n' "$$out" | sed -n 's/^test result: ok\. \([0-9][0-9]*\) passed.*/\1/p' | awk '{s+=$$1} END {print s+0}'); \
[ "$$n" -gt 0 ] || { echo "$(2): no test ran"; exit 1; }; \
echo "$(2): $$n passed ($(TEST_GROUP))"
endef

test-one:
	@test -n "$(DIR)" || { echo "test-one: set DIR"; exit 2; }
	@set -f; $(call group_sel,test-one); d="$(patsubst %/,%,$(DIR))"; \
	if [ -n "$(CODETEAM_ZONE)" ] && [ "$$d" = "$(patsubst %/,%,$(CODETEAM_ZONE))/rust" ] && [ ! -e "$$d" ]; then \
	  echo "test-one: zone $(CODETEAM_ZONE) has no Rust port folder: no tests"; exit 0; fi; \
	case "$$d" in \
	  .|crates) $(call run_counted,$(CARGO) test --offline --workspace $$sel $(CARGO_TEST_ARGS),test-one) ;; \
	  crates/*/tests/*.rs) [ -f "$$d" ] || { echo "test-one: $$d does not exist"; exit 2; }; \
	      c=$$(echo "$$d" | cut -d/ -f2); t=$$(basename "$$d" .rs); \
	      $(call run_counted,$(CARGO) test --offline -p "$$c" --test "$$t" $(CARGO_TEST_ARGS),test-one) ;; \
	  crates/*/*) echo "test-one: $$d is inside a crate; name the crate or a crates/<c>/tests/<f>.rs file"; exit 2 ;; \
	  crates/*) c=$$(echo "$$d" | cut -d/ -f2); \
	      [ -f "crates/$$c/Cargo.toml" ] || { echo "test-one: $$d names no crate"; exit 2; }; \
	      $(call run_counted,$(CARGO) test --offline -p "$$c" $$sel $(CARGO_TEST_ARGS),test-one) ;; \
	  *) echo "test-one: $$d is not ., crates, a crate or a crate test file"; exit 2 ;; \
	esac

test: TEST_GROUP = $(strip $(GROUP))
test:
	@set -f; $(call group_sel,test); \
	$(call run_counted,$(CARGO) test --offline --workspace $$sel $(CARGO_TEST_ARGS),test)

clippy:
	$(CARGO) clippy --offline --workspace --all-targets -- -D warnings

clean:
	$(CARGO) clean

tingclean:
	@if [ -d "$(CURDIR)/.git" ]; then echo "tingclean: $(CURDIR) is a base checkout; its shared index stays"; exit 0; fi; \
	if [ ! -d "$(TING_DIR)" ] || [ -L "$(TING_DIR)" ]; then echo "tingclean: no Ting index owned by $(CURDIR); nothing removed"; exit 0; fi; \
	n=0; bytes=0; \
	for f in "$(TING_DIR)"/ccting*.db "$(TING_DIR)"/ccting*.db-shm "$(TING_DIR)"/ccting*.db-wal "$(TING_DIR)"/writer.pid; do \
	  if [ -f "$$f" ] && [ ! -L "$$f" ]; then n=$$((n + 1)); bytes=$$((bytes + $$(wc -c < "$$f"))); fi; done; \
	echo "tingclean: removal withheld until Ting uninit is proven safe; $$n Ting files, $$bytes bytes in $(TING_DIR); nothing removed"
