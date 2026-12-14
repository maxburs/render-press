# Re-fetches the Seattle fixtures in this folder from data.seattle.gov and
# saves each slice exactly as the portal serves it. See README.md.
#
#   nu tests/fixtures/seattle/fetch.nu
#       rewrites fremont-bridge.csv and drawbridges.csv here
#
# The portal can revise its data, so tests read the committed files. Run this
# only to refresh them, and check the diff before committing.

const HERE = path self .
const PORTAL = "https://data.seattle.gov/resource"

# SODA returns only 1,000 rows unless asked for more, so each query sets a
# $limit well above the slice's size.
const SLICES = [
    {
        file: fremont-bridge.csv
        dataset: 65db-xm6k
        query: {
            "$limit": 50000
            "$order": "date"
            "$where": "date >= '2025-03-01T00:00:00' AND date < '2025-05-01T00:00:00'"
        }
    }
    {
        file: drawbridges.csv
        dataset: gm8h-9449
        query: {
            "$limit": 5000
            "$order": "opendatetime,entityid"
            "$where": "opendatetime >= '2025-07-01T00:00:00' AND opendatetime < '2025-08-01T00:00:00'"
        }
    }
]

def main [] {
    for slice in $SLICES {
        let url = $"($PORTAL)/($slice.dataset).csv?($slice.query | url build-query)"
        let body = http get --raw $url
        let rows = $body | from csv | length
        if $rows >= $slice.query."$limit" {
            error make {msg: $"($slice.file) has ($rows) rows, the most $limit allows: raise $limit"}
        }
        $body | save --force ($HERE | path join $slice.file)
        print $"($slice.file): ($rows) rows"
    }
}
