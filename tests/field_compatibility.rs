//! Compare the concrete field methods with the original `ff` implementations.

use ff::PrimeField;

fn next_word(state: &mut u64) -> u64 {
    *state ^= *state << 13;
    *state ^= *state >> 7;
    *state ^= *state << 17;
    *state
}

fn check_pair<F: PrimeField>(num: F, div: F) {
    let (is_square, root) = F::sqrt_ratio(&num, &div);
    let (expected_flag, expected_root) = ff::helpers::sqrt_ratio_generic(&num, &div);
    assert_eq!(is_square.unwrap_u8(), expected_flag.unwrap_u8());
    assert_eq!(root.to_repr().as_ref(), expected_root.to_repr().as_ref());

    for value in [num, div] {
        assert_eq!(
            value.is_zero().unwrap_u8(),
            value.ct_eq(&F::ZERO).unwrap_u8()
        );
    }
    if div == F::ZERO {
        assert_eq!(root, F::ZERO);
        assert_eq!(bool::from(is_square), num == F::ZERO);
    } else if bool::from(is_square) {
        assert_eq!(root.square() * div, num);
    } else {
        assert_eq!(root.square() * div, num * F::ROOT_OF_UNITY);
    }
}

fn check_field<F: PrimeField>(mut state: u64) {
    let boundary = [
        F::ZERO,
        F::ONE,
        -F::ONE,
        F::from(2),
        F::ROOT_OF_UNITY,
        F::from(u64::MAX),
    ];
    for num in boundary {
        for div in boundary {
            check_pair(num, div);
        }
    }

    // Sample canonical representations across the field, rather than only small integers.
    let mut values = Vec::new();
    for _ in 0..10_000 {
        let mut repr = F::Repr::default();
        for chunk in repr.as_mut().chunks_mut(8) {
            let bytes = next_word(&mut state).to_le_bytes();
            chunk.copy_from_slice(&bytes[..chunk.len()]);
        }
        if let Some(value) = Option::<F>::from(F::from_repr(repr)) {
            if value != F::ZERO {
                values.push(value);
                if values.len() == 24 {
                    break;
                }
            }
        }
    }
    assert_eq!(values.len(), 24);
    for i in 0..24 {
        check_pair(values[i], values[(i + 7) % 24]);
    }
    for i in 0..8 {
        let div = values[i + 8];
        let square = values[i].square() * div;
        check_pair(square, div);
        check_pair(square * F::ROOT_OF_UNITY, div);
        assert!(bool::from(F::sqrt_ratio(&square, &div).0));
        assert!(!bool::from(
            F::sqrt_ratio(&(square * F::ROOT_OF_UNITY), &div).0
        ));
    }
}

macro_rules! field_compatibility {
    ($name:ident, $field:ty) => {
        #[test]
        fn $name() {
            check_field::<$field>(0x93db26f39ead157b);
        }
    };
}

field_compatibility!(bls12381_fq, halo2curves::bls12381::Fq);
field_compatibility!(bls12381_fr, halo2curves::bls12381::Fr);
field_compatibility!(bn256_fq, halo2curves::bn256::Fq);
field_compatibility!(bn256_fr, halo2curves::bn256::Fr);
field_compatibility!(pasta_fp, halo2curves::pasta::Fp);
field_compatibility!(pasta_fq, halo2curves::pasta::Fq);
field_compatibility!(pluto_eris_fp, halo2curves::pluto_eris::Fp);
field_compatibility!(pluto_eris_fq, halo2curves::pluto_eris::Fq);
field_compatibility!(secp256k1_fp, halo2curves::secp256k1::Fp);
field_compatibility!(secp256k1_fq, halo2curves::secp256k1::Fq);
field_compatibility!(secp256r1_fp, halo2curves::secp256r1::Fp);
field_compatibility!(secp256r1_fq, halo2curves::secp256r1::Fq);
field_compatibility!(t256_fp, halo2curves::t256::Fp);
