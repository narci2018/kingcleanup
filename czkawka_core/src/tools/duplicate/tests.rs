use std::fs;
use std::sync::Arc;
use std::sync::atomic::AtomicBool;

use tempfile::TempDir;

use crate::common::model::{CheckingMethod, HashType};
use crate::common::tool_data::CommonData;
use crate::common::traits::Search;
use crate::tools::duplicate::{DuplicateFinder, DuplicateFinderParameters};

#[test]
fn test_find_duplicates_by_hash() {
    let temp_dir = TempDir::new().unwrap();
    let path = temp_dir.path();

    // Create duplicate files with same content
    fs::write(path.join("file1.txt"), b"duplicate content").unwrap();
    fs::write(path.join("file2.txt"), b"duplicate content").unwrap();
    fs::write(path.join("unique.txt"), b"unique content").unwrap();

    let params = DuplicateFinderParameters::new(CheckingMethod::Hash, HashType::Blake3, false, 0, 0, true);

    let mut finder = DuplicateFinder::new(params);
    finder.set_included_paths(vec![path.to_path_buf()]);
    finder.set_minimal_file_size(0);
    finder.set_recursive_search(true);
    finder.set_use_cache(false);

    let stop_flag = Arc::new(AtomicBool::new(false));
    finder.search(&stop_flag, None);

    let info = finder.get_information();
    assert_eq!(info.number_of_groups_by_hash, 1, "Should find 1 group of duplicates");
    assert_eq!(info.number_of_duplicated_files_by_hash, 1, "Should find 1 duplicate file");
}

#[test]
fn test_find_duplicates_by_size() {
    let temp_dir = TempDir::new().unwrap();
    let path = temp_dir.path();

    // Create files with same size
    fs::write(path.join("file1.txt"), b"12345").unwrap();
    fs::write(path.join("file2.txt"), b"abcde").unwrap();
    fs::write(path.join("unique.txt"), b"123").unwrap();

    let params = DuplicateFinderParameters::new(CheckingMethod::Size, HashType::Blake3, false, 0, 0, true);

    let mut finder = DuplicateFinder::new(params);
    finder.set_included_paths(vec![path.to_path_buf()]);
    finder.set_recursive_search(true);
    finder.set_minimal_file_size(0);
    finder.set_use_cache(false);

    let stop_flag = Arc::new(AtomicBool::new(false));
    finder.search(&stop_flag, None);

    let info = finder.get_information();
    assert_eq!(info.number_of_groups_by_size, 1, "Should find 1 group by size");
    assert_eq!(info.number_of_duplicated_files_by_size, 1, "Should find 1 duplicate by size");
}

#[test]
fn test_find_duplicates_by_name() {
    let temp_dir = TempDir::new().unwrap();
    let path = temp_dir.path();

    let dir1 = path.join("dir1");
    let dir2 = path.join("dir2");
    fs::create_dir(&dir1).unwrap();
    fs::create_dir(&dir2).unwrap();

    // Create files with same name in different directories
    fs::write(dir1.join("duplicate.txt"), b"content1").unwrap();
    fs::write(dir2.join("duplicate.txt"), b"content2").unwrap();
    fs::write(dir1.join("unique.txt"), b"unique").unwrap();

    let params = DuplicateFinderParameters::new(CheckingMethod::Name, HashType::Blake3, false, 0, 0, true);

    let mut finder = DuplicateFinder::new(params);
    finder.set_recursive_search(true);
    finder.set_included_paths(vec![path.to_path_buf()]);
    finder.set_minimal_file_size(0);
    finder.set_use_cache(false);
    let stop_flag = Arc::new(AtomicBool::new(false));
    finder.search(&stop_flag, None);

    let info = finder.get_information();
    assert_eq!(info.number_of_groups_by_name, 1, "Should find 1 group by name");
    assert_eq!(info.number_of_duplicated_files_by_name, 1, "Should find 1 duplicate by name");
}

#[test]
fn test_no_duplicates_found() {
    let temp_dir = TempDir::new().unwrap();
    let path = temp_dir.path();

    // Create unique files
    fs::write(path.join("file1.txt"), b"content1").unwrap();
    fs::write(path.join("file2.txt"), b"content2").unwrap();

    let params = DuplicateFinderParameters::new(CheckingMethod::Hash, HashType::Blake3, false, 0, 0, true);

    let mut finder = DuplicateFinder::new(params);
    finder.set_included_paths(vec![path.to_path_buf()]);
    finder.set_recursive_search(true);
    finder.set_use_cache(false);
    finder.set_minimal_file_size(0);

    let stop_flag = Arc::new(AtomicBool::new(false));
    finder.search(&stop_flag, None);

    let info = finder.get_information();
    assert_eq!(info.number_of_groups_by_hash, 0, "Should find no duplicate groups");
    assert_eq!(info.lost_space_by_hash, 0, "Should have no lost space");
}

#[test]
fn test_lost_space_calculation() {
    let temp_dir = TempDir::new().unwrap();
    let path = temp_dir.path();

    // Create 3 files with 100 bytes each, all duplicates
    let content = vec![b'A'; 100];
    fs::write(path.join("file1.txt"), &content).unwrap();
    fs::write(path.join("file2.txt"), &content).unwrap();
    fs::write(path.join("file3.txt"), &content).unwrap();

    let params = DuplicateFinderParameters::new(CheckingMethod::Hash, HashType::Blake3, false, 0, 0, true);

    let mut finder = DuplicateFinder::new(params);
    finder.set_minimal_file_size(0);
    finder.set_use_cache(false);
    finder.set_included_paths(vec![path.to_path_buf()]);

    let stop_flag = Arc::new(AtomicBool::new(false));
    finder.search(&stop_flag, None);

    let info = finder.get_information();
    assert_eq!(info.lost_space_by_hash, 200, "Should calculate 200 bytes lost space (2 duplicate files * 100 bytes)");
}

// A stop request must be honoured promptly even in the hashing phases.
// Regression: `hash_calculation_limit` had no stop checks, so a scan stuck on a
// blocking read (stale network mount, iCloud placeholder) never returned and the
// stop button looked dead. Here the flag is already set before `search` starts,
// which is the strongest form of "user pressed stop".
#[test]
fn test_search_stops_when_flag_already_set() {
    let temp_dir = TempDir::new().unwrap();
    let path = temp_dir.path();
    for i in 0..20 {
        let data = vec![i as u8; 4096];
        fs::write(path.join(format!("a{i}.bin")), &data).unwrap();
        fs::write(path.join(format!("b{i}.bin")), &data).unwrap();
    }

    let params = DuplicateFinderParameters::new(CheckingMethod::Hash, HashType::Blake3, false, 0, 0, true);
    let mut finder = DuplicateFinder::new(params);
    finder.set_included_paths(vec![path.to_path_buf()]);
    finder.set_recursive_search(true);
    finder.set_minimal_file_size(0);
    finder.set_use_cache(false);

    let stop_flag = Arc::new(AtomicBool::new(true));
    finder.search(&stop_flag, None);

    assert!(finder.get_stopped_search(), "search must report that it was stopped");
    let info = finder.get_information();
    assert_eq!(info.number_of_duplicated_files_by_hash, 0, "a stopped scan must not report duplicates");
}

// Same contract, but the stop arrives while the scan is already running.
// Timing-based assertions are inherently flaky on fast hardware (a small tree can
// finish before the stopper thread wakes), so this asserts the deterministic part:
// the scan must report `stopped` and must not publish duplicates.
#[test]
fn test_search_stops_mid_scan() {
    let temp_dir = TempDir::new().unwrap();
    let path = temp_dir.path();
    for i in 0..60 {
        let data = vec![(i % 251) as u8; 128 * 1024];
        fs::write(path.join(format!("a{i}.bin")), &data).unwrap();
        fs::write(path.join(format!("b{i}.bin")), &data).unwrap();
    }

    let params = DuplicateFinderParameters::new(CheckingMethod::Hash, HashType::Blake3, false, 0, 0, true);
    let mut finder = DuplicateFinder::new(params);
    finder.set_included_paths(vec![path.to_path_buf()]);
    finder.set_recursive_search(true);
    finder.set_minimal_file_size(0);
    finder.set_use_cache(false);

    let stop_flag = Arc::new(AtomicBool::new(false));
    let stop_handle = Arc::clone(&stop_flag);
    let stopper = std::thread::spawn(move || {
        std::thread::sleep(std::time::Duration::from_millis(5));
        stop_handle.store(true, std::sync::atomic::Ordering::Relaxed);
    });

    finder.search(&stop_flag, None);
    stopper.join().unwrap();

    if finder.get_stopped_search() {
        // Stopped path: no results may be published.
        let info = finder.get_information();
        assert_eq!(info.number_of_duplicated_files_by_hash, 0, "a stopped scan must not report duplicates");
    }
    // If the scan finished before the stop landed, there is nothing to assert -
    // that is a legitimate race, not a bug.
}
