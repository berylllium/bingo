extends AudioStreamPlayer


var total_seconds_elapsed: float = 0.0
var chance_to_play: float = 0.05 # 5%


func _ready() -> void:
	var timer := Timer.new()
	add_child(timer)
	timer.wait_time = 3600.0
	timer.one_shot = false
	timer.timeout.connect(_on_timeout)
	timer.start()
		

func _on_timeout():
	if randf() < chance_to_play:
			play()
