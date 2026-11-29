package
{
   import com.nitrome.engine.Debris;
   import com.nitrome.engine.Dot;
   import com.nitrome.engine.Encounter;
   import com.nitrome.engine.HiddenInt;
   import com.nitrome.engine.Levels;
   import com.nitrome.engine.Scroller;
   import com.nitrome.engine.Trig;
   import com.nitrome.engine.Util;
   import com.nitrome.engine_specific.Back;
   import com.nitrome.engine_specific.Bullet;
   import com.nitrome.engine_specific.Player;
   import com.nitrome.engine_specific.RayCast;
   import com.nitrome.engine_specific.TileMaker;
   import com.nitrome.engine_specific.TripWire;
   import com.nitrome.game.Key;
   import com.nitrome.game.Score;
   import com.nitrome.game.SoundManager;
   import flash.display.Graphics;
   import flash.display.MovieClip;
   import flash.display.Shape;
   import flash.display.Sprite;
   import flash.events.Event;
   import flash.events.KeyboardEvent;
   import flash.events.MouseEvent;
   import flash.geom.ColorTransform;
   import flash.ui.Keyboard;
   import flash.utils.getDefinitionByName;
   
   public class Game
   {
      
      public const ACTIVE:int = 2;
      
      public const IN_PLAY:int = 2;
      
      public var explosion_holder:Sprite;
      
      public var effect_holder:Sprite;
      
      public var game_paused:Boolean;
      
      public var alert_col:ColorTransform;
      
      public var start_msg:String;
      
      public const height:int = 400;
      
      public const SCALE:Number = 0.015625;
      
      public const EMPTY:int = 1;
      
      public var shaker:Sprite;
      
      public var scanners:Array;
      
      public var star_holder:Sprite;
      
      public var scroller:Scroller;
      
      public const DANGER_COL:int = 16580718;
      
      public const ALERT_COL_SPEED:Number = 3;
      
      public const scale:int = 64;
      
      public var completed:Boolean;
      
      public var debug:Graphics;
      
      public var blocks_in_play:Array;
      
      public var tile_holder:Sprite;
      
      public var canvas:Sprite;
      
      private var i:int;
      
      private var j:int;
      
      public const INACTIVE:int = 1;
      
      public var alert_count:int;
      
      public var sign_holder:Sprite;
      
      public var debris:Array;
      
      public const ONE80DIVIDEDBYPI:Number = 57.29577951308232;
      
      public var god_mode:Boolean;
      
      public var mouse_pressed:Boolean;
      
      public var bullet_holder:Sprite;
      
      public var state:int;
      
      public var shake_count:int;
      
      public var rope_holder:Shape;
      
      public var encounters:Array;
      
      public var spawnage:Array;
      
      public const ALERT_DELAY:int = 250;
      
      public var block_map:Array;
      
      public var alert_col_step:Number;
      
      public var monster_holder:Sprite;
      
      public var scan_holder:Sprite;
      
      public var frame_count:int;
      
      public var debug_stay:Graphics;
      
      public const width:int = 550;
      
      public const ALERT_COL_LIMIT:Number = 100;
      
      public var player_holder:Sprite;
      
      public const SAFE_COL:int = 4485631;
      
      public var start_x:int;
      
      public var background_holder:Sprite;
      
      public var dead_star_holder:Sprite;
      
      public var player:Player;
      
      public var start_y:int;
      
      public var alert_state:int;
      
      public var shake_array:Array = new Array(0,4,-4,3,-3,2,-2,1,-1);
      
      public var debris_holder:Sprite;
      
      public const GAME:int = 1;
      
      public var light_holder:Sprite;
      
      public var back:Back;
      
      public var spawn_holder:Sprite;
      
      public function Game(param1:Sprite, param2:Sprite, param3:Back)
      {
         super();
         this.canvas = param1;
         this.shaker = param2;
         this.back = param3;
         RayCast.init(this);
         param1.addEventListener(Event.ENTER_FRAME,this.transistionWait,false,0,true);
      }
      
      private function initSpawnage() : void
      {
         var _loc2_:int = 0;
         this.scroller.changeLayer(Scroller.ENCOUNTER_LAYER);
         var _loc1_:int = 0;
         while(_loc1_ < this.scroller.height)
         {
            _loc2_ = 0;
            while(_loc2_ < this.scroller.width)
            {
               if(TileMaker.isSpawn(this.block_map[_loc1_][_loc2_]))
               {
                  this.spawnage.push({
                     "x":_loc2_,
                     "y":_loc1_,
                     "id":this.scroller.map_array[_loc1_][_loc2_]
                  });
                  this.scroller.map_array[_loc1_][_loc2_] = 0;
               }
               _loc2_++;
            }
            _loc1_++;
         }
      }
      
      public function pauseGame(param1:Boolean = false) : void
      {
         var _loc2_:int = 0;
         if(!this.player.active)
         {
            return;
         }
         if(!this.game_paused)
         {
            Util.stopClips(this.canvas);
            this.game_paused = true;
            if(param1)
            {
               NitromeGame.timeline.popup_holder.launchPopUp("game_help");
            }
            else
            {
               NitromeGame.timeline.popup_holder.launchPopUp("game_paused");
            }
         }
         else
         {
            Util.startClips(this.canvas);
            _loc2_ = 0;
            while(_loc2_ < this.encounters.length)
            {
               this.encounters[_loc2_].unpause();
               _loc2_++;
            }
            NitromeGame.timeline.popup_holder.hidePopUp();
            this.game_paused = false;
         }
      }
      
      public function removeEncounter(param1:Encounter) : void
      {
         this.i = 0;
         while(this.i < this.encounters.length)
         {
            if(this.encounters[this.i] == param1)
            {
               this.encounters.splice(this.i,1);
               break;
            }
            ++this.i;
         }
      }
      
      private function initPlayer() : void
      {
         var _loc3_:String = null;
         var _loc1_:MovieClip = new PlayerMC();
         var _loc2_:MovieClip = new PlayerMC();
         this.player_holder.addChild(_loc1_);
         this.player = new Player(_loc1_,_loc2_,(this.scale >> 1) + this.start_x * this.scale,(-Player.height >> 1) + (this.start_y + 1) * this.scale,this);
         if(NitromeGame.selected_level == 10 || NitromeGame.selected_level == 20)
         {
            if(NitromeGame.selected_level == 10)
            {
               NitromeGame.timeline.boss_panel1.gotoAndPlay(2);
            }
            else if(NitromeGame.selected_level == 20)
            {
               NitromeGame.timeline.boss_panel2.gotoAndPlay(2);
            }
         }
         else
         {
            _loc3_ = NitromeGame.selected_level < 10 ? "0" : "";
            _loc3_ += NitromeGame.selected_level;
            NitromeGame.timeline.msg_panel.setMsg(_loc3_ + ": " + this.start_msg);
         }
      }
      
      public function clearAll() : void
      {
         this.canvas.transform.colorTransform = new ColorTransform();
         this.clearListeners();
         while(this.canvas.numChildren > 0)
         {
            this.canvas.removeChildAt(0);
         }
      }
      
      public function init() : void
      {
         this.background_holder = new Sprite();
         this.bullet_holder = new Sprite();
         this.tile_holder = new Sprite();
         this.monster_holder = new Sprite();
         this.star_holder = new Sprite();
         this.dead_star_holder = new Sprite();
         this.rope_holder = new Shape();
         this.player_holder = new Sprite();
         this.debris_holder = new Sprite();
         this.explosion_holder = new Sprite();
         this.effect_holder = new Sprite();
         this.sign_holder = new Sprite();
         this.spawn_holder = new Sprite();
         this.light_holder = new Sprite();
         this.scan_holder = new Sprite();
         var _loc1_:Shape = new Shape();
         var _loc2_:Shape = new Shape();
         this.debug = _loc1_.graphics;
         this.debug_stay = _loc2_.graphics;
         this.debug.lineStyle(2,65280);
         this.debug_stay.lineStyle(1,16711680);
         this.canvas.addChild(this.background_holder);
         this.canvas.addChild(this.dead_star_holder);
         this.canvas.addChild(this.scan_holder);
         this.canvas.addChild(this.tile_holder);
         this.canvas.addChild(this.bullet_holder);
         this.canvas.addChild(this.monster_holder);
         this.canvas.addChild(this.spawn_holder);
         this.canvas.addChild(this.rope_holder);
         this.canvas.addChild(this.star_holder);
         this.canvas.addChild(this.player_holder);
         this.canvas.addChild(this.effect_holder);
         this.canvas.addChild(this.sign_holder);
         this.canvas.addChild(this.debris_holder);
         this.canvas.addChild(this.explosion_holder);
         this.canvas.addChild(this.light_holder);
         this.canvas.addChild(_loc1_);
         this.canvas.addChild(_loc2_);
         this.encounters = new Array();
         this.scanners = new Array();
         this.debris = new Array();
         this.spawnage = new Array();
         this.frame_count = 0;
         NitromeGame.level_score = 0;
         this.state = this.GAME;
         this.game_paused = false;
         this.god_mode = false;
         this.alert_state = this.INACTIVE;
         this.alert_col = new ColorTransform();
         this.alert_col_step = this.ALERT_COL_SPEED;
         this.completed = false;
         NitromeGame.bonus.buddha = new HiddenInt(1);
         NitromeGame.bonus.stealth = new HiddenInt(1);
         NitromeGame.bonus.dodger = new HiddenInt(1);
         NitromeGame.bonus.cash_count = new HiddenInt();
         NitromeGame.bonus.egg_count = new HiddenInt();
         NitromeGame.bonus.target_count = new HiddenInt();
         NitromeGame.timeline.health_panel.gotoAndStop("_3");
         NitromeGame.timeline.alert_panel.alpha = 0;
         NitromeGame.timeline.score_panel.score.text = this.scoreString();
         if(NitromeGame.selected_level == 10 || NitromeGame.selected_level == 20)
         {
            NitromeGame.timeline.enemy_health_panel.visible = true;
         }
         else
         {
            NitromeGame.timeline.enemy_health_panel.visible = false;
         }
         this.loadLevel();
      }
      
      public function createBullet(param1:Number, param2:Number, param3:int) : void
      {
         var _loc4_:MovieClip = new BulletMC();
         _loc4_.x = param1;
         _loc4_.y = param2;
         this.bullet_holder.addChild(_loc4_);
         var _loc5_:Bullet = new Bullet(Trig.cos[param3],Trig.sin[param3],_loc4_,this);
      }
      
      private function mouseUp(param1:MouseEvent) : void
      {
         this.mouse_pressed = false;
      }
      
      public function textMessage(param1:String) : void
      {
         NitromeGame.timeline.text_panel.panel.message_text.text = param1;
         NitromeGame.timeline.text_panel.gotoAndPlay("popup_stay");
      }
      
      private function updateScanners() : void
      {
         this.i = 0;
         while(this.i < this.scanners.length)
         {
            if(!this.scanners[this.i].skip)
            {
               if(!this.scroller.intersects(this.scanners[this.i].collision_rect))
               {
                  this.scanners[this.i].skip = true;
               }
            }
            else if(this.scanners[this.i].skip)
            {
               if(this.scroller.intersects(this.scanners[this.i].collision_rect))
               {
                  this.scanners[this.i].skip = false;
                  if(this.scanners[this.i].type == TripWire.TURNING)
                  {
                     this.scanners[this.i].getCurrentAngle();
                  }
               }
            }
            ++this.i;
         }
      }
      
      private function debugKey(param1:KeyboardEvent) : void
      {
         if(Key.isDown(Key.P))
         {
            if(this.state == this.GAME)
            {
               this.pauseGame();
            }
         }
         if(Key.isDown(Key.H))
         {
            if(this.state == this.GAME)
            {
               this.pauseGame(true);
            }
         }
         if(Key.isDown(Keyboard.SPACE))
         {
         }
         if(Key.isDown(Key.N))
         {
            NitromeGame.timeline.game.clearListeners();
            ++NitromeGame.selected_level;
            NitromeGame.timeline.popup_holder.hidePopUp();
            if(NitromeGame.selected_level == 11)
            {
               NitromeGame.timeline.game.clearAll();
               NitromeGame.timeline.game = null;
               NitromeGame.timeline.gotoAndStop("vignette");
            }
            else
            {
               NitromeGame.transition.doTween("game_reset");
            }
         }
      }
      
      public function updateAlertState() : void
      {
         var _loc1_:int = 0;
         var _loc2_:String = null;
         if(this.alert_state == this.ACTIVE)
         {
            this.alert_col.blueOffset -= this.alert_col_step;
            this.alert_col.greenOffset -= this.alert_col_step;
            if(this.alert_col_step > 0)
            {
               if(this.alert_col.blueOffset <= -this.ALERT_COL_LIMIT)
               {
                  this.alert_col_step = -this.ALERT_COL_SPEED;
               }
            }
            else if(this.alert_col.blueOffset >= 0)
            {
               this.alert_col_step = this.ALERT_COL_SPEED;
            }
            this.canvas.transform.colorTransform = this.alert_col;
            if(NitromeGame.timeline.alert_panel.alpha < 1)
            {
               NitromeGame.timeline.alert_panel.alpha += 0.04;
            }
            else
            {
               --this.alert_count;
               _loc1_ = this.alert_count * 0.04 >> 0;
               _loc2_ = "" + (_loc1_ < 10 ? "0" + _loc1_ : _loc1_);
               NitromeGame.timeline.alert_panel.alert_time.text = _loc2_;
               if(this.alert_count <= 0)
               {
                  this.standdown();
               }
            }
         }
         else if(this.alert_state == this.INACTIVE)
         {
            if(this.alert_col.blueOffset < 0)
            {
               this.alert_col.blueOffset += this.ALERT_COL_SPEED;
               this.alert_col.greenOffset += this.ALERT_COL_SPEED;
               this.canvas.transform.colorTransform = this.alert_col;
            }
            if(NitromeGame.timeline.alert_panel.alpha > 0)
            {
               NitromeGame.timeline.alert_panel.alpha -= 0.04;
            }
         }
      }
      
      public function addScanner(param1:*) : void
      {
         this.scanners.push(param1);
      }
      
      public function scoreString() : String
      {
         var _loc1_:String = Score.value.toString();
         while(_loc1_.length < 7)
         {
            _loc1_ = "0" + _loc1_;
         }
         return _loc1_;
      }
      
      private function updateEncounters() : void
      {
         this.i = 0;
         while(this.i < this.encounters.length)
         {
            if(!this.encounters[this.i].skip)
            {
               if(Boolean(this.encounters[this.i].has_collision) && Boolean(this.encounters[this.i].intersects(this.player.collision_rect)))
               {
                  this.encounters[this.i].resolvePlayerCollision(this.player);
               }
               if(this.encounters[this.i].has_main)
               {
                  this.encounters[this.i].main();
               }
               if(!this.encounters[this.i].active)
               {
                  Util.stopClips(this.encounters[this.i].mc);
                  this.encounters[this.i].mc.parent.removeChild(this.encounters[this.i].mc);
                  this.encounters.splice(this.i,1);
                  --this.i;
               }
            }
            ++this.i;
         }
      }
      
      private function loadLevel() : void
      {
         this.decodeXML(Levels.getLevel(NitromeGame.selected_level));
      }
      
      public function decodeXML(param1:XML) : void
      {
         var _loc4_:XML = null;
         var _loc5_:Array = null;
         var _loc6_:Array = null;
         var _loc7_:int = 0;
         var _loc8_:int = 0;
         var _loc9_:String = null;
         var _loc10_:int = 0;
         var _loc11_:int = 0;
         var _loc12_:int = 0;
         var _loc13_:int = 0;
         var _loc2_:Array = new Array();
         var _loc3_:XML = param1.level[0];
         this.scroller = new Scroller(this,this.canvas,this.tile_holder,this.scale,parseInt(_loc3_.@width),parseInt(_loc3_.@height),this.width,this.height);
         this.start_x = parseInt(_loc3_.@start_x);
         this.start_y = parseInt(_loc3_.@start_y);
         for each(_loc4_ in param1.tiles)
         {
            _loc5_ = _loc4_.@values.split(",");
            this.i = 0;
            while(this.i < _loc5_.length)
            {
               _loc5_[this.i] = parseInt(_loc5_[this.i]);
               ++this.i;
            }
            _loc6_ = new Array();
            _loc7_ = 0;
            while(_loc7_ < this.scroller.height)
            {
               _loc6_.push(new Array());
               _loc8_ = 0;
               while(_loc8_ < this.scroller.width)
               {
                  _loc6_[_loc7_].push(_loc5_[_loc8_ + _loc7_ * this.scroller.width]);
                  _loc8_++;
               }
               _loc7_++;
            }
            if(this.scroller.layers == 4)
            {
               this.scroller.addTileLayer(this.sign_holder);
            }
            else if(this.scroller.layers == 0)
            {
               this.scroller.addTileLayer(this.background_holder);
            }
            this.scroller.addLayer(_loc6_);
         }
         for each(_loc4_ in param1.sign)
         {
            _loc9_ = _loc4_.@text;
            _loc10_ = parseInt(_loc4_.@n);
            _loc11_ = parseInt(_loc4_.@layer);
            _loc12_ = parseInt(_loc4_.@width);
            _loc13_ = parseInt(_loc4_.@height);
            _loc2_.push({
               "text":_loc9_,
               "n":_loc10_,
               "layer":_loc11_,
               "width":_loc12_,
               "height":_loc13_
            });
         }
         this.scroller.setSignage(_loc2_);
         this.start_msg = param1.msg[0].@text;
         this.block_map = this.scroller.map_array_layers[Scroller.BLOCK_LAYER];
         this.setBlocksInPlay();
         this.initScanners();
         this.initSpawnage();
         this.countCash();
         this.scroller.rezBeginning(this.start_x,this.start_y);
         this.frame_count = 1;
         this.initPlayer();
         this.addListeners();
         NitromeGame.timeline.loading_clip.gotoAndPlay("fade_out");
         NitromeGame.sound_manager.playMusic(SoundManager.GAME);
      }
      
      private function loadXML(param1:Event) : void
      {
         var _loc2_:XML = new XML(param1.target.data);
         this.decodeXML(_loc2_);
      }
      
      public function reset() : void
      {
         this.game_paused = true;
         this.clearAll();
         this.init();
      }
      
      private function floodFillBlocksInPlay(param1:Array, param2:int, param3:int, param4:int, param5:int) : Array
      {
         var _loc6_:Array = new Array();
         if(this.blocks_in_play[param3][param2] == this.EMPTY)
         {
            return _loc6_;
         }
         this.blocks_in_play[param3][param2] = this.EMPTY;
         if(param3 > 0 && !TileMaker.isBlock(param1[param3 - 1][param2]) && this.blocks_in_play[param3 - 1][param2] != this.EMPTY)
         {
            _loc6_.push(new Dot(param2,param3 - 1));
         }
         else if(param3 > 0 && TileMaker.isBlock(param1[param3 - 1][param2]))
         {
            this.blocks_in_play[param3 - 1][param2] = this.IN_PLAY;
         }
         if(param2 < param4 - 1 && !TileMaker.isBlock(param1[param3][param2 + 1]) && this.blocks_in_play[param3][param2 + 1] != this.EMPTY)
         {
            _loc6_.push(new Dot(param2 + 1,param3));
         }
         else if(param2 < param4 - 1 && TileMaker.isBlock(param1[param3][param2 + 1]))
         {
            this.blocks_in_play[param3][param2 + 1] = this.IN_PLAY;
         }
         if(param3 < param5 - 1 && !TileMaker.isBlock(param1[param3 + 1][param2]) && this.blocks_in_play[param3 + 1][param2] != this.EMPTY)
         {
            _loc6_.push(new Dot(param2,param3 + 1));
         }
         else if(param3 < param5 - 1 && TileMaker.isBlock(param1[param3 + 1][param2]))
         {
            this.blocks_in_play[param3 + 1][param2] = this.IN_PLAY;
         }
         if(param2 > 0 && !TileMaker.isBlock(param1[param3][param2 - 1]) && this.blocks_in_play[param3][param2 - 1] != this.EMPTY)
         {
            _loc6_.push(new Dot(param2 - 1,param3));
         }
         else if(param2 > 0 && TileMaker.isBlock(param1[param3][param2 - 1]))
         {
            this.blocks_in_play[param3][param2 - 1] = this.IN_PLAY;
         }
         if(param2 < param4 - 1 && param3 > 0 && TileMaker.isBlock(param1[param3 - 1][param2 + 1]))
         {
            this.blocks_in_play[param3 - 1][param2 + 1] = this.IN_PLAY;
         }
         if(param2 < param4 - 1 && param3 < param5 - 1 && TileMaker.isBlock(param1[param3 + 1][param2 + 1]))
         {
            this.blocks_in_play[param3 + 1][param2 + 1] = this.IN_PLAY;
         }
         if(param2 > 0 && param3 < param5 - 1 && TileMaker.isBlock(param1[param3 + 1][param2 - 1]))
         {
            this.blocks_in_play[param3 + 1][param2 - 1] = this.IN_PLAY;
         }
         if(param2 > 0 && param3 > 0 && TileMaker.isBlock(param1[param3 - 1][param2 - 1]))
         {
            this.blocks_in_play[param3 - 1][param2 - 1] = this.IN_PLAY;
         }
         return _loc6_;
      }
      
      private function updateShaker() : void
      {
         if(this.shake_count > 0)
         {
            this.shaker.y = this.shake_array[this.shake_count];
            if(++this.shake_count >= this.shake_array.length)
            {
               this.shaker.y = 0;
               this.shake_count = 0;
            }
         }
      }
      
      private function initScanners() : void
      {
         var _loc2_:int = 0;
         this.scroller.changeLayer(Scroller.ENCOUNTER_LAYER);
         var _loc1_:int = 0;
         while(_loc1_ < this.scroller.height)
         {
            _loc2_ = 0;
            while(_loc2_ < this.scroller.width)
            {
               if(TileMaker.isScanner(this.scroller.map_array[_loc1_][_loc2_]))
               {
                  this.scroller.tile_maker.mapElement(_loc2_,_loc1_);
               }
               _loc2_++;
            }
            _loc1_++;
         }
      }
      
      public function addScore(param1:int) : void
      {
         NitromeGame.level_score += param1;
         Score.value += param1;
         NitromeGame.timeline.score_panel.score.text = this.scoreString();
      }
      
      public function addDebris(param1:Number, param2:Number, param3:Number, ... rest) : void
      {
         var _loc6_:Debris = null;
         var _loc5_:int = 0;
         while(_loc5_ < rest.length)
         {
            _loc6_ = new (getDefinitionByName(rest[_loc5_]) as Class)();
            _loc6_.x = _loc6_._x = _loc6_.px = param1;
            _loc6_.y = _loc6_._y = _loc6_.py = param2;
            _loc6_.addVelocity(-5 + Math.random() * 10 + param3,-5 + Math.random() * 5 - 10);
            this.debris_holder.addChild(_loc6_);
            this.debris.push(_loc6_);
            _loc5_++;
         }
      }
      
      public function hideTextMessage() : void
      {
         NitromeGame.timeline.text_panel.gotoAndPlay("hide");
      }
      
      public function clearListeners() : void
      {
         this.canvas.removeEventListener(Event.ENTER_FRAME,this.main);
         Key.stage.removeEventListener(MouseEvent.MOUSE_DOWN,this.mouseDown);
         Key.stage.removeEventListener(MouseEvent.MOUSE_UP,this.mouseUp);
         Key.stage.removeEventListener(KeyboardEvent.KEY_DOWN,this.debugKey);
         Key.forceClearKeys();
      }
      
      public function transistionWait(param1:Event) : void
      {
         if(!NitromeGame.timeline.tt.tweening)
         {
            this.canvas.removeEventListener(Event.ENTER_FRAME,this.transistionWait);
            this.init();
         }
      }
      
      public function standdown() : void
      {
         if(this.alert_state == this.INACTIVE)
         {
            return;
         }
         this.alert_state = this.INACTIVE;
         this.j = 0;
         while(this.j < this.encounters.length)
         {
            this.encounters[this.j].standdown();
            ++this.j;
         }
         NitromeGame.timeline.alert_panel.alert_time.text = "SAFE";
         NitromeGame.timeline.alert_panel.alert_time.textColor = this.SAFE_COL;
      }
      
      public function addEncounter(param1:Encounter) : void
      {
         this.encounters.push(param1);
      }
      
      public function alert() : void
      {
         if(this.alert_state == this.ACTIVE)
         {
            return;
         }
         NitromeGame.sound_manager.playSound("alert");
         NitromeGame.bonus.stealth.value = 0;
         NitromeGame.timeline.alert_panel.alert_time.text = "DANGER";
         NitromeGame.timeline.alert_panel.alert_time.textColor = this.DANGER_COL;
         this.alert_state = this.ACTIVE;
         this.j = 0;
         while(this.j < this.encounters.length)
         {
            this.encounters[this.j].alert();
            ++this.j;
         }
         if(this.player.rope.length > 0)
         {
            if(RayCast.cast(this.player.rope_end,this.block_map) != null)
            {
               this.mouse_pressed = false;
            }
         }
         this.alert_col = new ColorTransform(1,1,1,1,0,0,0);
         this.alert_count = this.ALERT_DELAY;
      }
      
      public function addListeners() : void
      {
         this.canvas.addEventListener(Event.ENTER_FRAME,this.main,false,0,true);
         Key.stage.addEventListener(MouseEvent.MOUSE_DOWN,this.mouseDown);
         Key.stage.addEventListener(MouseEvent.MOUSE_UP,this.mouseUp);
         Key.stage.addEventListener(KeyboardEvent.KEY_DOWN,this.debugKey);
      }
      
      private function setBlocksInPlay() : void
      {
         var _loc5_:int = 0;
         var _loc6_:Array = null;
         var _loc7_:Array = null;
         this.blocks_in_play = new Array();
         var _loc1_:Array = this.block_map;
         var _loc2_:int = 0;
         while(_loc2_ < this.scroller.height)
         {
            this.blocks_in_play[_loc2_] = new Array();
            _loc5_ = 0;
            while(_loc5_ < this.scroller.width)
            {
               this.blocks_in_play[_loc2_].push(0);
               _loc5_++;
            }
            _loc2_++;
         }
         var _loc3_:Array = this.floodFillBlocksInPlay(_loc1_,this.start_x,this.start_y,this.scroller.width,this.scroller.height);
         var _loc4_:int = 0;
         while(_loc4_ < this.scroller.width * this.scroller.height)
         {
            _loc6_ = new Array();
            this.i = 0;
            while(this.i < _loc3_.length)
            {
               _loc7_ = this.floodFillBlocksInPlay(_loc1_,_loc3_[this.i].x,_loc3_[this.i].y,this.scroller.width,this.scroller.height);
               if(_loc7_.length > 0)
               {
                  _loc6_ = _loc6_.concat(_loc7_);
               }
               ++this.i;
            }
            _loc3_ = _loc6_;
            if(_loc3_.length == 0)
            {
               break;
            }
            _loc4_++;
         }
      }
      
      private function updateDebris() : void
      {
         this.i = 0;
         while(this.i < this.debris.length)
         {
            this.debris[this.i].main();
            if(!this.debris[this.i].active || !Util.onScreen(this.debris[this.i].x,this.debris[this.i].y,this,50))
            {
               this.debris[this.i].parent.removeChild(this.debris[this.i]);
               this.debris.splice(this.i,1);
               --this.i;
            }
            ++this.i;
         }
      }
      
      private function levelPath() : String
      {
         var _loc1_:String = "" + NitromeGame.selected_level;
         if(NitromeGame.selected_level < 10)
         {
            _loc1_ = "0" + NitromeGame.selected_level;
         }
         return NitromeGame.getSwfPath() + "levels/" + NitromeGame.getLevelName(NitromeGame.selected_level,".xml");
      }
      
      public function main(param1:Event) : void
      {
         this.debug.clear();
         this.debug.lineStyle(2,65280);
         if(!this.game_paused)
         {
            if(this.player.active)
            {
               this.player.main();
            }
            this.scan_holder.graphics.clear();
            this.updateEncounters();
            this.updateDebris();
            this.updateShaker();
            this.updateScanners();
            this.updateAlertState();
            ++this.frame_count;
         }
      }
      
      private function countCash() : void
      {
         var _loc2_:int = 0;
         this.scroller.changeLayer(Scroller.ENCOUNTER_LAYER);
         var _loc1_:int = 0;
         while(_loc1_ < this.scroller.height)
         {
            _loc2_ = 0;
            while(_loc2_ < this.scroller.width)
            {
               if(this.scroller.map_array[_loc1_][_loc2_] == 375)
               {
                  ++NitromeGame.bonus.cash_count.value;
               }
               if(this.scroller.map_array[_loc1_][_loc2_] == 396)
               {
                  ++NitromeGame.bonus.egg_count.value;
               }
               if(this.scroller.map_array[_loc1_][_loc2_] == 398)
               {
                  ++NitromeGame.bonus.target_count.value;
               }
               _loc2_++;
            }
            _loc1_++;
         }
      }
      
      public function gameOver() : void
      {
         NitromeGame.timeline.popup_holder.launchPopUp("game_over");
      }
      
      public function levelComplete() : void
      {
         if(this.completed)
         {
            return;
         }
         this.completed = true;
         this.player.running = false;
         if(NitromeGame.bonus.buddha.value)
         {
            this.addScore(10000);
         }
         if(NitromeGame.bonus.dodger.value)
         {
            this.addScore(1000);
         }
         if(NitromeGame.bonus.stealth.value)
         {
            this.addScore(1000);
         }
         if(NitromeGame.bonus.cash_count.value == 0)
         {
            this.addScore(1000);
         }
         if(NitromeGame.selected_level >= NitromeGame.total_levels)
         {
            NitromeGame.timeline.popup_holder.launchPopUp("final_level_complete");
         }
         else
         {
            NitromeGame.timeline.popup_holder.launchPopUp("level_complete");
            NitromeGame.setLevelUnlocked(NitromeGame.selected_level + 1);
         }
      }
      
      private function mouseDown(param1:MouseEvent) : void
      {
         this.mouse_pressed = true;
      }
   }
}

