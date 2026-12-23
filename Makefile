CARGO ?= cargo
GROUP ?= unit
.PHONY: check test-one test clippy clean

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
