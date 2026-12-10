# Integer conversion components

These diagnostic cases separate construction and extraction. The original
round-trip cases remain the acceptance benchmarks.

```rbel code
(set integer-profile-999 (rbel/integer/from-text "999")
     integer-profile-1000 (rbel/integer/from-text "1000")
     integer-profile-large (rbel/integer/from-text "-18446744073709551616000000000000000000"))
```

```rbel id=construct-999 example
(do (rbel/integer/from-text "999") 'done)
=> done
```

```rbel id=extract-999 example
(rbel/integer/to-text integer-profile-999)
=> "999"
```

```rbel id=public-prs-999 example
(prs integer-profile-999)
=> "999"
```

```rbel id=reference-number-999 example
(rbel/integer/reference-number integer-profile-999)
=> t
```

```rbel id=int-999 example
(int integer-profile-999)
=> t
```

```rbel id=construct-1000 example
(do (rbel/integer/from-text "1000") 'done)
=> done
```

```rbel id=extract-1000 example
(rbel/integer/to-text integer-profile-1000)
=> "1000"
```

```rbel id=construct-large example
(do (rbel/integer/from-text "-18446744073709551616000000000000000000") 'done)
=> done
```

```rbel id=validate-large-text example
(rbel/integer/text-valid "-18446744073709551616000000000000000000")
=> t
```

```rbel id=canonical-large-text example
(rbel/integer/canonical-text "-18446744073709551616000000000000000000")
=> "-18446744073709551616000000000000000000"
```

```rbel id=extract-large example
(rbel/integer/to-text integer-profile-large)
=> "-18446744073709551616000000000000000000"
```
