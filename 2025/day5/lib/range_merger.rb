class RangeMerger
    class << self
        def merge(fresh_ingredient_ranges)
            # merge the fresh ingredient ranges such that none overlap
            return [] if fresh_ingredient_ranges.empty?

            merged_fresh_ingredient_ranges = []

            low_index = 0
            high_index = 0
            max_end = fresh_ingredient_ranges[0][1].to_i
            
            while high_index < fresh_ingredient_ranges.length - 1
                # Track the maximum end value across all overlapping ranges
                current_end = fresh_ingredient_ranges[high_index][1].to_i
                max_end = [max_end, current_end].max
                
                # if the high range index is less than the low range of the next range then
                # add the range to the merged list and increment both indexes
                if max_end < fresh_ingredient_ranges[high_index+1][0].to_i
                    merged_fresh_ingredient_ranges << [fresh_ingredient_ranges[low_index][0], max_end.to_s]
                    low_index = high_index + 1
                    high_index += 1
                    max_end = fresh_ingredient_ranges[low_index][1].to_i
                else 
                    # otherwise the ranges overlap so merge them by incrementing the high index
                    high_index += 1
                end
            end

            # Track max_end for the last group
            max_end = [max_end, fresh_ingredient_ranges[high_index][1].to_i].max
            
            # add the last range to the merged list
            merged_fresh_ingredient_ranges << [fresh_ingredient_ranges[low_index][0], max_end.to_s]
            merged_fresh_ingredient_ranges
        end
    end
end

