class IngredientInventoryParser
    class << self
        def parse(file_name)
            file_path = File.join(Dir.pwd, file_name)
            fresh_ingredient_ranges = []
            ingredients = []
            File.open(file_path, "r") do |file|
                file.each_line do |line|
                    break if line == "\n"
                    fresh_ingredient_ranges << line.chomp.split("-")
                end
                file.each_line do |line|
                    ingredients << line.chomp
                end
            end
            { fresh_ingredient_ranges: fresh_ingredient_ranges, ingredients: ingredients }
        end
    end
end