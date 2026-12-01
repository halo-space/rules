# Change: Support indexed action targets

Allow `assign` actions to write existing array elements using targets such as
`order.items[0].price`. Object fields keep their current strict intermediate
object behavior and fact envelope identity remains read-only.
