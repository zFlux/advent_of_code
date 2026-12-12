require 'minitest/autorun'
require_relative 'range_merger'

class RangeMergerTest < Minitest::Test
    def test_empty_array
        # Edge case: empty array - should return empty array
        assert_equal [], RangeMerger.merge([])
    end

    def test_single_range
        ranges = [["10", "20"]]
        assert_equal [["10", "20"]], RangeMerger.merge(ranges)
    end

    def test_two_non_overlapping_ranges
        ranges = [["10", "20"], ["30", "40"]]
        assert_equal [["10", "20"], ["30", "40"]], RangeMerger.merge(ranges)
    end

    def test_two_overlapping_ranges
        ranges = [["10", "25"], ["20", "40"]]
        assert_equal [["10", "40"]], RangeMerger.merge(ranges)
    end

    def test_two_adjacent_ranges
        ranges = [["10", "20"], ["20", "30"]]
        assert_equal [["10", "30"]], RangeMerger.merge(ranges)
    end

    def test_range_completely_contained
        # Edge case: one range completely contained within another
        # Note: Current implementation may not handle this correctly
        # It should merge to the maximum end value of all overlapping ranges
        ranges = [["10", "50"], ["20", "30"]]
        result = RangeMerger.merge(ranges)
        # The correct behavior would be [["10", "50"]]
        # But current implementation may produce [["10", "30"]]
        assert_equal [["10", "50"]], result, "Ranges should merge to maximum end value when one is contained"
    end

    def test_max_end_value_not_at_high_index
        # Bug fix test: When merging overlapping ranges, the maximum end value
        # may be at low_index or any intermediate range, not just at high_index.
        # The algorithm must track max_end across all overlapping ranges.
        ranges = [["10", "100"], ["20", "30"], ["25", "40"]]
        result = RangeMerger.merge(ranges)
        assert_equal [["10", "100"]], result, "Should merge to maximum end value (100) even though it's at low_index, not high_index"
    end

    def test_progressive_overlap_max_end_in_middle
        # Bug fix test: Maximum end value can be in the middle of overlapping ranges
        ranges = [["10", "30"], ["20", "50"], ["25", "40"]]
        result = RangeMerger.merge(ranges)
        assert_equal [["10", "50"]], result, "Should merge to maximum end value (50) even though it's in the middle range"
    end

    def test_multiple_overlapping_ranges
        ranges = [["10", "20"], ["15", "25"], ["20", "30"], ["35", "40"]]
        assert_equal [["10", "30"], ["35", "40"]], RangeMerger.merge(ranges)
    end

    def test_all_ranges_overlap
        ranges = [["10", "20"], ["15", "25"], ["20", "30"], ["25", "35"]]
        assert_equal [["10", "35"]], RangeMerger.merge(ranges)
    end

    def test_multiple_groups_of_overlapping_ranges
        ranges = [["10", "20"], ["15", "25"], ["50", "60"], ["55", "65"], ["100", "110"]]
        assert_equal [["10", "25"], ["50", "65"], ["100", "110"]], RangeMerger.merge(ranges)
    end

    def test_single_element_ranges
        ranges = [["10", "10"], ["15", "15"], ["20", "20"]]
        assert_equal [["10", "10"], ["15", "15"], ["20", "20"]], RangeMerger.merge(ranges)
    end

    def test_single_element_overlapping_with_range
        # Edge case: single element range overlapping with a larger range
        ranges = [["10", "20"], ["15", "15"], ["25", "30"]]
        result = RangeMerger.merge(ranges)
        # Should merge ["10", "20"] and ["15", "15"] into ["10", "20"]
        assert_equal [["10", "20"], ["25", "30"]], result, "Single element range should merge with overlapping range"
    end

    def test_large_numbers
        ranges = [["1000000", "2000000"], ["1500000", "2500000"]]
        assert_equal [["1000000", "2500000"]], RangeMerger.merge(ranges)
    end

    def test_string_numbers_conversion
        ranges = [["10", "20"], ["15", "25"]]
        result = RangeMerger.merge(ranges)
        assert_equal [["10", "25"]], result
        # Verify the result maintains string format
        assert_equal String, result[0][0].class
        assert_equal String, result[0][1].class
    end
end

