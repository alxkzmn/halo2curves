# Removing cyclic curve trait bounds

`CurveExt` describes projective curve points; `CurveAffine` describes affine points; `Coordinates` stores two base-field values. Aeneas must translate the traits and data types into Lean definitions. It rejects a group when trait definitions and data types depend on each other in a cycle, before generating Lean for that group.

- `CurveExt::AffineExt` lists the required affine operations explicitly. Requiring the full `CurveAffine` trait here would create `CurveExt → CurveAffine → CurveExt`, because `CurveAffine::CurveExt` refers back to `CurveExt`. The explicit bounds retain the curve/scalar relationships and the scalar ordering requirement.
- `CurveAffineCoordinates` supplies the affine `Base` associated type. `Coordinates<C>` requires only that trait to store its two values. Requiring the full `CurveAffine` trait would create `CurveAffine → Coordinates → CurveAffine`, because the affine trait has a method returning coordinates. The shared curve macro implements the smaller trait for each affine type.
- Coordinate regression tests cover all 14 curves, including validation, identity, accessors, conversions, conditional selection, and layout.

Generic callers using extended affine methods through `CurveExt::AffineExt` must require `CurveAffine` explicitly. Qualified affine `Base` references use `CurveAffineCoordinates`. Curve arithmetic and coordinate validation retain their original implementations.
