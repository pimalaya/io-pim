//! Instances handed out one while none authenticated, then up to the
//! pool's maximum.

use io_pim::pool::PimPool;

#[test]
fn a_cold_pool_hands_out_one_instance() {
    let mut pool = PimPool::<u32>::new(4);
    let mut made = 0;
    let mut make = || -> Result<u32, ()> {
        made += 1;
        Ok(made)
    };

    let instances = pool.take(10, &mut make).unwrap();
    assert_eq!(instances, [1]);

    assert_eq!(pool.put(1, false), None);
    assert_eq!(pool.take(10, &mut make).unwrap(), [1]);
}

#[test]
fn a_warm_pool_hands_out_idle_ones_first_up_to_its_maximum() {
    let mut pool = PimPool::<u32>::new(3);
    let mut made = 0;
    let mut make = || -> Result<u32, ()> {
        made += 1;
        Ok(made)
    };

    let first = pool.take(10, &mut make).unwrap();
    assert_eq!(pool.put(first[0], true), None);

    let instances = pool.take(10, &mut make).unwrap();
    assert_eq!(instances, [1, 2, 3]);

    let instances = pool.take(2, &mut make).unwrap();
    assert_eq!(instances, [4, 5]);
}

#[test]
fn a_full_pool_gives_back_what_it_does_not_keep() {
    let mut pool = PimPool::<u32>::new(2);

    assert_eq!(pool.put(1, true), None);
    assert_eq!(pool.put(2, true), None);
    assert_eq!(pool.put(3, true), Some(3));

    assert_eq!(pool.drain(), [1, 2]);
    assert!(pool.drain().is_empty());
}

#[test]
fn a_failing_factory_fails_the_take() {
    let mut pool = PimPool::<u32>::new(2);
    assert_eq!(pool.take(1, || Err("bad config")), Err("bad config"));
    assert_eq!(pool.take(0, || Err("bad config")), Ok(vec![]));
}
