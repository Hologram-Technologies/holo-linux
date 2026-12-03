Feature: catalog

  Whether a catalog of machines is acceptable before the page offers it.

  @KK-01 @build
  Scenario: The kernel answers catalog ok with the count only when the catalog passes, in this order, its length and count, every id, every label and no duplicate id
    Given the kernel model in app/src
    When prism-code check has the Lean kernel prove Proofs.Catalog.catalog_applies_every_rule and Proofs.Catalog.refusal_precedence
    Then the statement holds for every request
    And prism-code build replays a two-entry catalog answered catalog ok 2

  @KK-02 @build @rejects
  Scenario: The kernel answers invalid request to a catalog whose count is not 1 to 24 or whose length is not 2 bytes plus 40 per entry, and an accepted catalog fits the 1024-byte request maximum
    Given the kernel model in app/src
    When prism-code check has the Lean kernel prove Proofs.Catalog.shape_exactly, Proofs.Catalog.shape_within_maximum and Proofs.Catalog.refusal_precedence
    Then the statement holds for every request
    And prism-code build replays catalogs answered invalid request

  @KK-03 @build @rejects
  Scenario: The kernel answers invalid id to a catalog with an id that does not start with a-z, 0-9 or a dash, or that has a byte other than these or a zero, or a nonzero byte after a zero
    Given the kernel model in app/src
    When prism-code check has the Lean kernel prove Proofs.Catalog.id_applies_every_rule, Proofs.Catalog.char_range, Proofs.Catalog.pad_range, Proofs.Catalog.gap_closes and Proofs.Catalog.refusal_precedence
    Then the statement holds for every id
    And prism-code build replays catalogs answered invalid id

  @KK-04 @build @rejects
  Scenario: The kernel answers invalid label to a catalog with an all-zero digest once its length and ids are valid
    Given the kernel model in app/src
    When prism-code check has the Lean kernel prove Proofs.Catalog.label_nonzero and Proofs.Catalog.refusal_precedence
    Then the statement holds for every digest
    And prism-code build replays a catalog answered invalid label

  @KK-05 @build @rejects
  Scenario: The kernel answers duplicate id to a catalog in which two entries share an id once its length, ids and labels are valid
    Given the kernel model in app/src
    When prism-code check has the Lean kernel prove Proofs.Catalog.same_id_symmetric, Proofs.Catalog.same_id_reflexive and Proofs.Catalog.refusal_precedence
    Then the statement holds for every pair of entries
    And prism-code build replays a catalog answered duplicate id
