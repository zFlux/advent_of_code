class BinarySearch
    class << self
        def search(merged_fresh_ingredient_ranges, ingredient)
            low = 0
            high = merged_fresh_ingredient_ranges.length - 1
            while low <= high
                mid = (low + high) / 2
                if merged_fresh_ingredient_ranges[mid][0].to_i <= ingredient.to_i && merged_fresh_ingredient_ranges[mid][1].to_i >= ingredient.to_i
                    return true
                elsif merged_fresh_ingredient_ranges[mid][0].to_i > ingredient.to_i
                    high = mid - 1
                else
                    low = mid + 1
                end
            end

            false
        end
    end
end

