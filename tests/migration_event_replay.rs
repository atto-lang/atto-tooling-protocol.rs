//! Exercise the existing actor event envelope independently of proposed
//! semantic fact messages. A replay must not silently merge stale event IDs.
use atto_tooling_protocol::decode_stream;

#[test]
fn replay_preserves_order_and_causal_edges() {
    let baseline = "v1 0 1 compiler send -\nv1 1 2 index receive 1\nv1 1 3 index timer 2";
    let decoded = decode_stream(baseline).unwrap();
    assert_eq!(decoded.iter().map(ToString::to_string).collect::<Vec<_>>().join("\n"), baseline);
    assert_eq!(decoded.iter().map(|e| e.cause).collect::<Vec<_>>(), vec![None, Some(1), Some(2)]);
    for mutant in [
        "v1 0 1 compiler send -\nv1 1 2 index receive 3",
        "v1 0 1 compiler send -\nv1 1 1 index receive 1",
        "v1 2 1 compiler send -\nv1 1 2 index receive 1",
        "v2 0 1 compiler send -",
    ] {
        assert!(decode_stream(mutant).is_err(), "{mutant}");
    }
}
