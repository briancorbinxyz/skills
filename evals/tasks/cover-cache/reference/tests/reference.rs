use depot::cache::Cache;

#[test]
fn an_entry_lasts_until_its_time_is_up_read_or_not() {
    let mut cache = Cache::new(2, 60);
    cache.put("a", "1", 0);
    assert_eq!(cache.get("a", 59), Some("1".into()));
    assert_eq!(cache.get("a", 60), None);
}

#[test]
fn the_one_used_longest_ago_goes() {
    let mut cache = Cache::new(2, 60);
    cache.put("a", "1", 0);
    cache.put("b", "2", 0);
    cache.get("a", 1);
    cache.put("c", "3", 2);
    assert_eq!((cache.get("a", 3), cache.get("b", 3)), (Some("1".into()), None));
}

#[test]
fn one_whose_time_is_up_goes_first() {
    let mut cache = Cache::new(2, 60);
    cache.put("old", "1", 0);
    cache.put("new", "2", 30);
    cache.get("old", 31);
    cache.put("c", "3", 60);
    assert_eq!(cache.get("new", 61), Some("2".into()));
    assert_eq!(cache.held(), 2);
}

#[test]
fn putting_again_replaces_and_starts_afresh() {
    let mut cache = Cache::new(2, 60);
    cache.put("a", "1", 0);
    cache.put("a", "2", 50);
    assert_eq!(cache.held(), 1);
    assert_eq!(cache.get("a", 100), Some("2".into()));
}

#[test]
fn a_cache_of_none_holds_none() {
    let mut cache = Cache::new(0, 60);
    cache.put("a", "1", 0);
    assert_eq!(cache.held(), 0);
}
