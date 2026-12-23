CARGO ?= cargo
GROUP ?= unit
CLASS ?= unit
.PHONY: check test-one test clippy clean

check:
	$(CARGO) clippy --offline --workspace --all-targets -- -D warnings

define run_counted
out=$$($(1) 2>&1); rc=$$?; printf '%s\n' "$$out"; \
[ $$rc -eq 0 ] || exit $$rc; \
n=$$(printf '%s\n' "$$out" | sed -n 's/^test result: ok\. \([0-9][0-9]*\) passed.*/\1/p' | awk '{s+=$$1} END {print s+0}'); \
[ "$$n" -gt 0 ] || { echo "$(2): no test ran"; exit 1; }; \
echo "$(2): $$n passed"
endef

test-one:
	@test -n "$(DIR)" || { echo "test-one: set DIR"; exit 2; }
	@set -f; case "$(CLASS)" in unit) sel="--lib" ;; integration) sel="--test *" ;; all) sel="" ;; \
	  *) echo "test-one: CLASS must be unit, integration or all"; exit 2 ;; esac; \
	case "$(DIR)" in \
	  crates/*) c=$$(echo "$(DIR)" | sed 's#^crates/##; s#/.*##'); \
	      $(call run_counted,$(CARGO) test --offline -p "$$c" $$sel $(CARGO_TEST_ARGS),test-one) ;; \
	  .) $(call run_counted,$(CARGO) test --offline --workspace $$sel $(CARGO_TEST_ARGS),test-one) ;; \
	  *) echo "test-one: DIR form not known: $(DIR)"; exit 2 ;; \
	esac

test:
	@set -f; case "$(GROUP)" in unit) sel="--lib" ;; integration) sel="--test *" ;; all) sel="" ;; \
	  *) echo "test: GROUP must be unit, integration or all"; exit 2 ;; esac; \
	$(call run_counted,$(CARGO) test --offline --workspace $$sel $(CARGO_TEST_ARGS),test)

clippy:
	$(CARGO) clippy --offline --workspace --all-targets -- -D warnings

clean:
	$(CARGO) clean
