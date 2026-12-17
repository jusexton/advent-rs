YEAR=$1
PACKAGES=$(cargo metadata --format-version 1 | jq -r '.packages[] | .name' | grep "sol_${YEAR}")
for package in $PACKAGES; do
    cargo run --release --quiet -p $package
done
