require 'minitest/autorun'
require_relative 'binary_search'

class BinarySearchTest < Minitest::Test
    def test_empty_array
        assert_equal false, BinarySearch.search([], "10")
    end

    def test_single_range_ingredient_found
        ranges = [["10", "20"]]
        assert_equal true, BinarySearch.search(ranges, "15")
    end

    def test_single_range_ingredient_at_lower_boundary
        ranges = [["10", "20"]]
        assert_equal true, BinarySearch.search(ranges, "10")
    end

    def test_single_range_ingredient_at_upper_boundary
        ranges = [["10", "20"]]
        assert_equal true, BinarySearch.search(ranges, "20")
    end

    def test_single_range_ingredient_below_range
        ranges = [["10", "20"]]
        assert_equal false, BinarySearch.search(ranges, "5")
    end

    def test_single_range_ingredient_above_range
        ranges = [["10", "20"]]
        assert_equal false, BinarySearch.search(ranges, "25")
    end

    def test_multiple_ranges_ingredient_found_in_first_range
        ranges = [["10", "20"], ["30", "40"], ["50", "60"]]
        assert_equal true, BinarySearch.search(ranges, "15")
    end

    def test_multiple_ranges_ingredient_found_in_middle_range
        ranges = [["10", "20"], ["30", "40"], ["50", "60"]]
        assert_equal true, BinarySearch.search(ranges, "35")
    end

    def test_multiple_ranges_ingredient_found_in_last_range
        ranges = [["10", "20"], ["30", "40"], ["50", "60"]]
        assert_equal true, BinarySearch.search(ranges, "55")
    end

    def test_multiple_ranges_ingredient_below_all_ranges
        ranges = [["10", "20"], ["30", "40"], ["50", "60"]]
        assert_equal false, BinarySearch.search(ranges, "5")
    end

    def test_multiple_ranges_ingredient_above_all_ranges
        ranges = [["10", "20"], ["30", "40"], ["50", "60"]]
        assert_equal false, BinarySearch.search(ranges, "65")
    end

    def test_multiple_ranges_ingredient_between_ranges
        ranges = [["10", "20"], ["30", "40"], ["50", "60"]]
        assert_equal false, BinarySearch.search(ranges, "25")
    end

    def test_multiple_ranges_ingredient_at_boundary_between_ranges
        ranges = [["10", "20"], ["30", "40"], ["50", "60"]]
        assert_equal false, BinarySearch.search(ranges, "21")
    end

    def test_ingredient_at_exact_lower_boundary
        ranges = [["10", "20"], ["30", "40"]]
        assert_equal true, BinarySearch.search(ranges, "10")
    end

    def test_ingredient_at_exact_upper_boundary
        ranges = [["10", "20"], ["30", "40"]]
        assert_equal true, BinarySearch.search(ranges, "20")
    end

    def test_ingredient_just_below_lower_boundary
        ranges = [["10", "20"], ["30", "40"]]
        assert_equal false, BinarySearch.search(ranges, "9")
    end

    def test_ingredient_just_above_upper_boundary
        ranges = [["10", "20"], ["30", "40"]]
        assert_equal false, BinarySearch.search(ranges, "21")
    end

    def test_single_element_range_ingredient_found
        ranges = [["10", "10"]]
        assert_equal true, BinarySearch.search(ranges, "10")
    end

    def test_single_element_range_ingredient_not_found
        ranges = [["10", "10"]]
        assert_equal false, BinarySearch.search(ranges, "9")
        assert_equal false, BinarySearch.search(ranges, "11")
    end

    def test_large_numbers
        ranges = [["1000000", "2000000"], ["3000000", "4000000"]]
        assert_equal true, BinarySearch.search(ranges, "1500000")
        assert_equal false, BinarySearch.search(ranges, "2500000")
    end

    def test_string_ingredient_conversion
        ranges = [["10", "20"]]
        # Test that string numbers are properly converted
        assert_equal true, BinarySearch.search(ranges, "15")
        assert_equal true, BinarySearch.search(ranges, "10")
        assert_equal true, BinarySearch.search(ranges, "20")
    end

    def test_many_ranges_ingredient_found
        ranges = [["10", "20"], ["30", "40"], ["50", "60"], ["70", "80"], ["90", "100"]]
        assert_equal true, BinarySearch.search(ranges, "75")
    end

    def test_many_ranges_ingredient_not_found
        ranges = [["10", "20"], ["30", "40"], ["50", "60"], ["70", "80"], ["90", "100"]]
        assert_equal false, BinarySearch.search(ranges, "85")
    end
end

