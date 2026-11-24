Feature: paging

  Whether a page access is allowed, and the error code of the fault when it is not.

  @KP-01 @build
  Scenario: An access to a page that is not present is never allowed
    Given the kernel model in app/src
    When prism-code check has the Lean kernel prove Proofs.Paging.absent_faults
    Then the statement holds for every request

  @KP-02 @build
  Scenario: A user-mode access never reaches a supervisor page and never writes a read-only page
    Given the kernel model in app/src
    When prism-code check has the Lean kernel prove Proofs.Paging.user_isolated and Proofs.Paging.user_read_only
    Then the statement holds for every request

  @KP-03 @build
  Scenario: With write protection on, no access in any mode writes a read-only page
    Given the kernel model in app/src
    When prism-code check has the Lean kernel prove Proofs.Paging.write_protect
    Then the statement holds for every request

  @KP-04 @build
  Scenario: With no-execute enabled, no instruction is fetched from a no-execute page
    Given the kernel model in app/src
    When prism-code check has the Lean kernel prove Proofs.Paging.no_execute
    Then the statement holds for every request

  @KP-05 @build
  Scenario: With SMEP the supervisor never fetches from a user page, and with SMAP applying it never reads or writes one
    Given the kernel model in app/src
    When prism-code check has the Lean kernel prove Proofs.Paging.smep_holds and Proofs.Paging.smap_holds
    Then the statement holds for every request

  @KP-06 @build
  Scenario: A page-fault error code is at most 23, and at least 4 for a user-mode access
    Given the kernel model in app/src
    When prism-code check has the Lean kernel prove Proofs.Paging.code_bounds
    Then the statement holds for every request
