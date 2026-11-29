package com.nitrome.engine_specific
{
   import com.nitrome.engine.Dot;
   import com.nitrome.engine.Encounter;
   import com.nitrome.engine.HiddenInt;
   import com.nitrome.engine.Particle;
   import com.nitrome.engine.Rect;
   import com.nitrome.engine.Util;
   import com.nitrome.game.Key;
   import flash.display.Bitmap;
   import flash.display.BitmapData;
   import flash.display.BlendMode;
   import flash.display.MovieClip;
   import flash.display.Shape;
   import flash.display.Sprite;
   import flash.geom.Matrix;
   import flash.geom.Point;
   import flash.geom.Rectangle;
   import flash.ui.Keyboard;
   
   public class Player extends Particle
   {
      
      public static const scale:int = 64;
      
      public static const SCALE:Number = 0.015625;
      
      public static const ROPE_ALPHA_FADE:Number = 0.1;
      
      public static const MIN_ROPE_SPEED:Number = 3;
      
      public static const MAX_ROPE_SPEED:Number = 10;
      
      public static const MAX_ROPE_LENGTH:int = 800;
      
      public static const EXTEND_ROPE_OFF_DELAY:int = 10;
      
      public static const width:int = 24;
      
      public static const height:int = 42;
      
      public static const HURT_DELAY:int = 50;
      
      public static const OUCH_DELAY:int = 10;
      
      public static const OUCH_DEATH_DELAY:int = 20;
      
      public static const WALLSLIDE_DELAY:int = 25;
      
      public static const THROW_DELAY:int = 2;
      
      public static const READY_DELAY:int = 2;
      
      public static const JUMP_FRAME_DELAY:* = 3;
      
      public static const SWING_FLOOR_DELAY:* = 5;
      
      private static const JUMP_DELAY:Number = 5.8;
      
      private static const JUMP_DECAY:Number = 0.7;
      
      private static const MIN_KICK:* = 1.5;
      
      private static const MAX_KICK:* = 4;
      
      public static const NUM_STARS:int = 20;
      
      private static const GRAVITY_X:Number = 0;
      
      private static const GRAVITY_Y:Number = 1.3;
      
      private static const DAMPING_X:Number = 0.55;
      
      private static const SWING_DAMPING_X:Number = 0.99;
      
      private static const DAMPING_Y:Number = 0.99;
      
      private static const WALLSLIDE_DAMPING_Y:Number = 0.85;
      
      private static const FORCED_WALLSLIDE_DAMPING_Y:Number = 0.6;
      
      private static const FLOOR_DEPTH:int = 6;
      
      private static const READY:int = 1;
      
      private static const THROW:int = 2;
      
      private static const LOST:int = 4;
      
      public static const SPEED:Number = 7.5;
      
      public static const RUNNING:int = 1;
      
      public static const JUMPING:int = 2;
      
      public static const STEALTH:int = 4;
      
      public static const SWINGING:int = 8;
      
      public static const DEAD:int = 16;
      
      public static const UP:int = 1;
      
      public static const RIGHT:int = 2;
      
      public static const DOWN:int = 4;
      
      public static const LEFT:int = 8;
      
      public static const UP_RIGHT:int = 16;
      
      public static const DOWN_RIGHT:int = 32;
      
      public static const DOWN_LEFT:int = 64;
      
      public static const UP_LEFT:int = 128;
      
      public static const RUNNING_LEFT:int = 1;
      
      public static const RUNNING_RIGHT:int = 2;
      
      public static const WAIT_RIGHT:int = 4;
      
      public static const WAIT_LEFT:int = 8;
      
      public static const JUMP_RIGHT:int = 16;
      
      public static const JUMP_LEFT:int = 32;
      
      public static const FALL_RIGHT:int = 64;
      
      public static const FALL_LEFT:int = 128;
      
      public static const WALL_RIGHT:int = 256;
      
      public static const WALL_LEFT:int = 512;
      
      public static const STEALTH_ANIM:int = 1024;
      
      public static const DAMPING_STEP:Number = 0.001;
      
      public static const START_DELAY:int = 10;
      
      public var virtual_canvas_x:Number;
      
      public var virtual_canvas_y:Number;
      
      public var stealth_outline:Sprite;
      
      public var rope_end:Rope;
      
      public var hurt:Boolean;
      
      public var trail_holder:Sprite;
      
      public var scroll_rect:Rect;
      
      public var last_mc_x:int;
      
      public var last_mc_y:int;
      
      public var left_arm:MovieClip;
      
      public var walljump_right:Boolean;
      
      public var rope_end_length:Number;
      
      public var bc:RayCastReport;
      
      public var map_x:int;
      
      public var map_y:int;
      
      public var health:HiddenInt;
      
      public var total_rope_length:Number;
      
      public var stars:Array;
      
      public var g:Game;
      
      private var i:int;
      
      public var platform:Block;
      
      public var cx:Number;
      
      public var cy:Number;
      
      public var damping_x:Number;
      
      public var scroll_target_x:Number;
      
      public var right_stealth_arm:MovieClip;
      
      public var scroll_target_y:Number;
      
      public var throw_count:int;
      
      public var falling:Boolean;
      
      private var block:Block;
      
      public var state:int;
      
      public var dx:Number;
      
      public var dy:Number;
      
      public var wallslide_block:Block;
      
      public var wallslide_collisions:int;
      
      public var crushed:Boolean;
      
      public var ouch_count:int;
      
      public var dir:int;
      
      public var lockrope:Boolean;
      
      public var stealth_rect:Rectangle;
      
      public var shot_below:Boolean;
      
      public var anchor:RopeAnchor;
      
      public var rope_speed:Number;
      
      public var vy:Number;
      
      public var firing_state:int;
      
      public var vx:Number;
      
      public var ouch:Boolean;
      
      public var collision_rect:Rect;
      
      public var keys_pressed:int;
      
      public var last_canvas_x:Number;
      
      public var last_canvas_y:Number;
      
      public var hurt_count:int;
      
      public var eye_glow:Sprite;
      
      public var anim_state:int;
      
      public var map_rect:Rect;
      
      public var stealth_bitmap:Bitmap;
      
      public var arm_state:int;
      
      public var start_count:int;
      
      public var walljump_left:Boolean;
      
      public var extend_rope_off_count:int;
      
      public var rope:Array;
      
      public var wallslide_count:int;
      
      public var swing_kick:Number;
      
      public var active:Boolean;
      
      public var jump_pressed:Boolean;
      
      public var collision_array:Array;
      
      public var wall_slide_right:MovieClip;
      
      public var stealth_bitmapdata:BitmapData;
      
      public var arm_angle:Number;
      
      public var jump_frame_count:int;
      
      public var left_trail_holder:Shape;
      
      public var right_trail_holder:Shape;
      
      public var level_completed:Boolean;
      
      public var swing_floor_count:int;
      
      public var wall_slide_left:MovieClip;
      
      public var eye_trail_left:Trail;
      
      public var ready_count:int;
      
      public var colliding:Boolean;
      
      public var stealth_matrix:Matrix;
      
      public var collisions:int;
      
      public var scroll_x:Number;
      
      public var scroll_y:Number;
      
      public var point:Point;
      
      public var eye_trail_right:Trail;
      
      public var mc:MovieClip;
      
      public var dist:Number;
      
      public var stealth_mask:MovieClip;
      
      public var right_arm:MovieClip;
      
      public var running:Boolean;
      
      public var jump_count:Number;
      
      public var rope_alpha:Number;
      
      public var stealth_pressed:Boolean;
      
      public var left_stealth_arm:MovieClip;
      
      private var arm_pos:Dot;
      
      public function Player(param1:MovieClip, param2:MovieClip, param3:int, param4:int, param5:Game)
      {
         super(param3,param4);
         this.state = STEALTH;
         this.dir = RIGHT;
         this.colliding = false;
         this.falling = false;
         this.firing_state = 0;
         this.jump_pressed = false;
         this.wallslide_count = 0;
         this.walljump_left = false;
         this.walljump_right = false;
         this.jump_frame_count = 0;
         this.extend_rope_off_count = 0;
         this.jump_count = 0;
         this.rope_speed = MIN_ROPE_SPEED;
         this.arm_state = 0;
         this.anim_state = 0;
         this.throw_count = 0;
         this.ready_count = 0;
         this.swing_floor_count = 0;
         this.running = false;
         this.active = true;
         this.start_count = START_DELAY;
         this.shot_below = false;
         this.g = param5;
         this.mc = param1;
         this.stealth_mask = param2;
         param1.x = this.last_mc_x = param3 >> 0;
         param1.y = this.last_mc_y = (param4 >> 0) + (height >> 1);
         this.map_x = param3 * SCALE >> 0;
         this.map_y = param4 * SCALE >> 0;
         this.swing_kick = MIN_KICK;
         this.platform = param5.block_map[this.map_y + 1][this.map_x].b;
         this.health = new HiddenInt(3);
         NitromeGame.timeline.health_panel.gotoAndStop("_3");
         this.collision_rect = new Rect(0,0,0,0);
         this.updateCollisionRect();
         this.collision_array = new Array(4);
         this.map_rect = param5.scroller.map_rect;
         this.scroll_rect = new Rect(NitromeGame.timeline.scroll_border.x,NitromeGame.timeline.scroll_border.y,NitromeGame.timeline.scroll_border.width,NitromeGame.timeline.scroll_border.height);
         NitromeGame.timeline.scroll_border.visible = false;
         this.scroll_x = 0;
         this.scroll_y = this.scroll_rect.height;
         this.scroll_target_x = -param1.x + this.scroll_rect.x + this.scroll_x;
         this.scroll_target_y = -param1.y + this.scroll_rect.y + this.scroll_y;
         this.scroll_target_x = Math.min(0,this.scroll_target_x);
         this.scroll_target_y = Math.min(0,this.scroll_target_y);
         this.scroll_target_x = Math.max(-param5.scroller.width * scale + param5.width,this.scroll_target_x);
         this.scroll_target_y = Math.max(-param5.scroller.height * scale + param5.height,this.scroll_target_y);
         param5.canvas.x = 0.1 + this.scroll_target_x >> 0;
         param5.canvas.y = 0.1 + this.scroll_target_y >> 0;
         this.virtual_canvas_x = param5.canvas.x;
         this.virtual_canvas_y = param5.canvas.y;
         this.scrolling();
         param5.scroller.reset();
         this.damping_x = DAMPING_X;
         this.rope = new Array();
         this.stars = new Array();
         this.arm_pos = new Dot();
         this.left_arm = new LeftArmMC();
         this.right_arm = new RightArmMC();
         this.left_stealth_arm = new LeftArmMC();
         this.right_stealth_arm = new RightArmMC();
         param5.player_holder.addChild(this.left_arm);
         param5.player_holder.addChild(this.right_arm);
         param2.addChild(this.left_stealth_arm);
         param2.addChild(this.right_stealth_arm);
         this.stealth_bitmapdata = new BitmapData(80,80,true,16777215);
         this.stealth_bitmap = new Bitmap(this.stealth_bitmapdata);
         param5.player_holder.addChild(this.stealth_bitmap);
         param5.player_holder.addChild(param2);
         this.stealth_bitmap.alpha = 1;
         param2.cacheAsBitmap = true;
         this.stealth_bitmap.cacheAsBitmap = true;
         this.stealth_bitmap.mask = param2;
         this.stealth_matrix = new Matrix();
         this.stealth_rect = new Rectangle(0,0,this.stealth_bitmap.width,this.stealth_bitmap.height);
         this.stealth_pressed = false;
         this.stealth_outline = new StealthOutlineMC();
         this.stealth_outline.blendMode = BlendMode.OVERLAY;
         param5.player_holder.addChild(this.stealth_outline);
         this.stealth_outline.alpha = 0;
         this.eye_glow = new EyeGlowMC();
         this.eye_glow.alpha = 0;
         param5.player_holder.addChild(this.eye_glow);
         this.wall_slide_left = new WallSlideLeftMC();
         this.wall_slide_right = new WallSlideRightMC();
         this.wall_slide_left.alpha = 0;
         this.wall_slide_right.alpha = 0;
         param5.player_holder.addChild(this.wall_slide_left);
         param5.player_holder.addChild(this.wall_slide_right);
         this.trail_holder = new Sprite();
         this.left_trail_holder = new Shape();
         this.right_trail_holder = new Shape();
         param5.player_holder.addChild(this.trail_holder);
         this.trail_holder.addChild(this.left_trail_holder);
         this.trail_holder.addChild(this.right_trail_holder);
         this.point = new Point();
         this.point = Util.localToLocal(this.point,param1.body.left_eye,param5.canvas);
         this.eye_trail_left = new Trail(this.point.x,this.point.y,7,0.6);
         this.point = Util.localToLocal(this.point,param1.body.right_eye,param5.canvas);
         this.eye_trail_right = new Trail(this.point.x,this.point.y,7,0.6);
         this.lockrope = false;
         Key.forceClearKeys();
      }
      
      public function updateArms() : void
      {
         if(this.ouch)
         {
            this.right_stealth_arm.visible = false;
            this.left_stealth_arm.visible = false;
            this.right_arm.visible = false;
            this.left_arm.visible = false;
            return;
         }
         if(this.state == STEALTH)
         {
            this.right_stealth_arm.visible = false;
            this.left_stealth_arm.visible = false;
            this.right_arm.visible = false;
            this.left_arm.visible = false;
            return;
         }
         if(this.dir == RIGHT)
         {
            this.left_arm.visible = false;
            this.right_arm.visible = this.mc.visible;
            this.left_stealth_arm.visible = false;
            this.right_stealth_arm.visible = true;
         }
         else if(this.dir == LEFT)
         {
            this.right_arm.visible = false;
            this.left_arm.visible = this.mc.visible;
            this.right_stealth_arm.visible = false;
            this.left_stealth_arm.visible = true;
         }
         if(this.firing_state)
         {
            if(this.firing_state == READY)
            {
               this.left_arm.rotation = 0;
               this.left_arm.gotoAndStop("ready");
               this.right_arm.rotation = 0;
               this.right_arm.gotoAndStop("ready");
               this.left_stealth_arm.rotation = 0;
               this.left_stealth_arm.gotoAndStop("ready");
               this.right_stealth_arm.rotation = 0;
               this.right_stealth_arm.gotoAndStop("ready");
            }
            else if(this.firing_state == THROW && this.throw_count > 0)
            {
               if(this.anchor != null)
               {
                  if(!this.anchor.locked)
                  {
                     if(this.dir == LEFT)
                     {
                        this.arm_angle = this.g.ONE80DIVIDEDBYPI * this.anchor.rope.atan2();
                     }
                     else if(this.dir == RIGHT)
                     {
                        this.arm_angle = this.g.ONE80DIVIDEDBYPI * this.anchor.rope.atan2();
                        this.arm_angle += 180;
                     }
                  }
                  else if(this.rope_end != null)
                  {
                     if(this.dir == LEFT)
                     {
                        this.arm_angle = this.g.ONE80DIVIDEDBYPI * this.rope_end.atan2();
                     }
                     else if(this.dir == RIGHT)
                     {
                        this.arm_angle = this.g.ONE80DIVIDEDBYPI * this.rope_end.atan2();
                        this.arm_angle += 180;
                     }
                  }
                  this.arm_state = this.sideOf(this.arm_angle);
                  this.left_arm.rotation = this.arm_angle;
                  this.right_arm.rotation = this.arm_angle;
                  this.left_stealth_arm.rotation = this.arm_angle;
                  this.right_stealth_arm.rotation = this.arm_angle;
               }
               if(this.arm_state == RIGHT)
               {
                  this.left_arm.gotoAndStop("right");
                  this.right_arm.gotoAndStop("right");
                  this.left_stealth_arm.gotoAndStop("right");
                  this.right_stealth_arm.gotoAndStop("right");
               }
               else if(this.arm_state == LEFT)
               {
                  this.left_arm.gotoAndStop("left");
                  this.right_arm.gotoAndStop("left");
                  this.left_stealth_arm.gotoAndStop("left");
                  this.right_stealth_arm.gotoAndStop("left");
               }
            }
            else
            {
               this.left_arm.rotation = 0;
               this.right_arm.rotation = 0;
               this.left_stealth_arm.rotation = 0;
               this.right_stealth_arm.rotation = 0;
               if(this.state == RUNNING && this.running)
               {
                  this.left_arm.gotoAndStop("run_rest");
                  this.right_arm.gotoAndStop("run_rest");
                  this.left_stealth_arm.gotoAndStop("run_rest");
                  this.right_stealth_arm.gotoAndStop("run_rest");
               }
               else if(this.state == RUNNING && !this.running || Boolean(this.state == SWINGING) && Boolean(this.collisions & DOWN))
               {
                  this.left_arm.gotoAndStop("wait_rest");
                  this.right_arm.gotoAndStop("wait_rest");
                  this.left_stealth_arm.gotoAndStop("wait_rest");
                  this.right_stealth_arm.gotoAndStop("wait_rest");
               }
               else if(this.state == JUMPING && !this.falling)
               {
                  this.left_arm.gotoAndStop("jump_rest");
                  this.right_arm.gotoAndStop("jump_rest");
                  this.left_stealth_arm.gotoAndStop("jump_rest");
                  this.right_stealth_arm.gotoAndStop("jump_rest");
               }
               else if(this.state == JUMPING && this.falling && this.wallslide_count == 0 && !(this.collisions & DOWN) || this.state == SWINGING)
               {
                  this.left_arm.gotoAndStop("fall_rest");
                  this.right_arm.gotoAndStop("fall_rest");
                  this.left_stealth_arm.gotoAndStop("fall_rest");
                  this.right_stealth_arm.gotoAndStop("fall_rest");
               }
               else if(this.state == JUMPING && this.falling && Boolean(this.wallslide_count))
               {
                  this.left_arm.gotoAndStop("wall_rest");
                  this.right_arm.gotoAndStop("wall_rest");
                  this.left_stealth_arm.gotoAndStop("wall_rest");
                  this.right_stealth_arm.gotoAndStop("wall_rest");
               }
            }
         }
         else
         {
            this.left_arm.rotation = 0;
            this.right_arm.rotation = 0;
            this.left_stealth_arm.rotation = 0;
            this.right_stealth_arm.rotation = 0;
            if(this.state == RUNNING && this.running)
            {
               this.left_arm.gotoAndStop("run_rest");
               this.right_arm.gotoAndStop("run_rest");
               this.left_stealth_arm.gotoAndStop("run_rest");
               this.right_stealth_arm.gotoAndStop("run_rest");
            }
            else if(this.state == RUNNING && !this.running || Boolean(this.state == SWINGING) && Boolean(this.collisions & DOWN))
            {
               this.left_arm.gotoAndStop("wait_rest");
               this.right_arm.gotoAndStop("wait_rest");
               this.left_stealth_arm.gotoAndStop("wait_rest");
               this.right_stealth_arm.gotoAndStop("wait_rest");
            }
            else if(this.state == JUMPING && !this.falling)
            {
               this.left_arm.gotoAndStop("jump_rest");
               this.right_arm.gotoAndStop("jump_rest");
               this.left_stealth_arm.gotoAndStop("jump_rest");
               this.right_stealth_arm.gotoAndStop("jump_rest");
            }
            else if(this.state == JUMPING && this.falling && this.wallslide_count == 0 && !(this.collisions & DOWN) || this.state == SWINGING)
            {
               this.left_arm.gotoAndStop("fall_rest");
               this.right_arm.gotoAndStop("fall_rest");
               this.left_stealth_arm.gotoAndStop("fall_rest");
               this.right_stealth_arm.gotoAndStop("fall_rest");
            }
            else if(this.state == JUMPING && this.falling && Boolean(this.wallslide_count))
            {
               this.left_arm.gotoAndStop("wall_rest");
               this.right_arm.gotoAndStop("wall_rest");
               this.left_stealth_arm.gotoAndStop("wall_rest");
               this.right_stealth_arm.gotoAndStop("wall_rest");
            }
         }
         if(this.mc.body != null)
         {
            this.arm_pos = ArmPos.getPos(this.arm_pos,this.mc.currentLabel,this.mc.body.currentFrame);
         }
         else
         {
            this.arm_pos = ArmPos.getPos(this.arm_pos,this.mc.currentLabel);
         }
         this.left_stealth_arm.x = this.arm_pos.x;
         this.left_stealth_arm.y = this.arm_pos.y;
         this.right_stealth_arm.x = this.arm_pos.x;
         this.right_stealth_arm.y = this.arm_pos.y;
         this.left_arm.x = this.arm_pos.x + this.mc.x;
         this.left_arm.y = this.arm_pos.y + this.mc.y;
         this.right_arm.x = this.arm_pos.x + this.mc.x;
         this.right_arm.y = this.arm_pos.y + this.mc.y;
         if(this.state == STEALTH)
         {
            this.right_stealth_arm.visible = false;
            this.left_stealth_arm.visible = false;
            this.right_arm.visible = false;
            this.left_arm.visible = false;
         }
      }
      
      public function createRope() : void
      {
         this.rope = new Array();
         this.rope_end = new Rope(this.anchor,this);
         this.rope.push(this.rope_end);
         if(this.rope_end.b.y > this.rope_end.a.y)
         {
            if(this.rope_end.rest_len > height)
            {
               this.rope_end.rest_len -= height * 0.6;
            }
            else
            {
               this.rope_end.rest_len *= 0.8;
            }
            this.rope_end.stiffness *= 0.3;
         }
         this.total_rope_length = this.rope_end_length = this.rope_end.rest_len;
         this.state = SWINGING;
         this.damping_x = SWING_DAMPING_X;
         this.falling = true;
         this.platform = null;
      }
      
      public function tidyUp() : void
      {
         this.collision_rect = new Rect();
         this.mc.visible = false;
         this.left_arm.visible = false;
         this.right_arm.visible = false;
         this.stealth_bitmap.visible = false;
         this.stealth_outline.visible = false;
         this.right_trail_holder.graphics.clear();
         this.left_trail_holder.graphics.clear();
         this.g.rope_holder.graphics.clear();
         this.g.mouse_pressed = false;
         this.running = false;
         this.g.rope_holder.graphics.clear();
         if(this.anchor != null)
         {
            this.anchor.convertToStar();
         }
         var _loc1_:int = 0;
         while(_loc1_ < this.stars.length)
         {
            this.stars[_loc1_].kill();
            _loc1_++;
         }
         var _temp_1:* = this;
         this.map_y = 0;
         _temp_1.map_x = 0;
      }
      
      public function updateMC() : void
      {
         if(this.state == STEALTH)
         {
            this.stealthScreenGrab();
         }
         this.last_mc_x = this.mc.x;
         this.last_mc_y = this.mc.y;
         this.mc.x = x + 0.1 >> 0;
         this.mc.y = (y + 0.1 >> 0) + (height >> 1);
         this.stealth_bitmap.x = this.mc.x - this.stealth_bitmap.width * 0.5;
         this.stealth_bitmap.y = this.mc.y - this.stealth_bitmap.height;
         this.stealth_mask.x = this.mc.x;
         this.stealth_mask.y = this.mc.y;
         if(this.state == STEALTH)
         {
            this.stealth_outline.x = this.eye_glow.x = this.mc.x;
            this.stealth_outline.y = this.eye_glow.y = this.mc.y;
            if(this.stealth_bitmap.alpha < 1)
            {
               this.stealth_bitmap.alpha += 0.1;
            }
            if(this.stealth_outline.alpha < 1)
            {
               this.stealth_outline.alpha += 0.2;
            }
            if(this.eye_glow.alpha < 1)
            {
               this.eye_glow.alpha += 0.2;
            }
         }
         else
         {
            if(this.stealth_bitmap.alpha > 0)
            {
               this.stealth_bitmap.alpha -= 0.02;
            }
            if(this.stealth_outline.alpha > 0)
            {
               this.stealth_outline.alpha -= 0.2;
            }
            if(this.eye_glow.alpha > 0)
            {
               this.eye_glow.alpha = 0;
            }
         }
         if(!this.ouch && this.state == JUMPING && this.falling && Boolean(this.wallslide_count))
         {
            this.wall_slide_left.x = this.mc.x - (width >> 1);
            this.wall_slide_right.x = this.mc.x + (width >> 1);
            this.wall_slide_left.y = this.wall_slide_right.y = this.mc.y;
         }
         else
         {
            if(this.wall_slide_left.alpha > 0)
            {
               this.wall_slide_left.alpha -= 0.1;
            }
            if(this.wall_slide_right.alpha > 0)
            {
               this.wall_slide_right.alpha -= 0.1;
            }
         }
         this.updateTrails();
         if(this.state == RUNNING && this.running)
         {
            if(this.dir == RIGHT)
            {
               if(this.left_trail_holder.alpha > 0)
               {
                  this.left_trail_holder.alpha -= 0.1;
               }
               else if(this.right_trail_holder.alpha < 1)
               {
                  this.right_trail_holder.alpha += 0.2;
               }
            }
            else if(this.dir == LEFT)
            {
               if(this.right_trail_holder.alpha > 0)
               {
                  this.right_trail_holder.alpha -= 0.1;
               }
               else if(this.left_trail_holder.alpha < 1)
               {
                  this.left_trail_holder.alpha += 0.2;
               }
            }
         }
         else
         {
            if(this.right_trail_holder.alpha < 1)
            {
               this.right_trail_holder.alpha += 0.2;
            }
            if(this.left_trail_holder.alpha < 1)
            {
               this.left_trail_holder.alpha += 0.2;
            }
         }
         if(this.left_trail_holder.alpha > 0)
         {
            this.left_trail_holder.graphics.clear();
            this.left_trail_holder.graphics.moveTo(this.eye_trail_left.dots[this.eye_trail_left.dots.length - 1].x,this.eye_trail_left.dots[this.eye_trail_left.dots.length - 1].y);
            this.i = 1;
            while(this.i < this.eye_trail_left.dots.length)
            {
               this.left_trail_holder.graphics.lineStyle(2,65280,0.035 * this.i);
               this.left_trail_holder.graphics.lineTo(this.eye_trail_left.dots[this.i].x,this.eye_trail_left.dots[this.i].y);
               ++this.i;
            }
         }
         if(this.right_trail_holder.alpha > 0)
         {
            this.right_trail_holder.graphics.clear();
            this.right_trail_holder.graphics.moveTo(this.eye_trail_right.dots[this.eye_trail_right.dots.length - 1].x,this.eye_trail_right.dots[this.eye_trail_right.dots.length - 1].y);
            this.i = 1;
            while(this.i < this.eye_trail_right.dots.length)
            {
               this.right_trail_holder.graphics.lineStyle(2,65280,0.035 * this.i);
               this.right_trail_holder.graphics.lineTo(this.eye_trail_right.dots[this.i].x,this.eye_trail_right.dots[this.i].y);
               ++this.i;
            }
         }
         if(!(this.state & DEAD))
         {
            if(NitromeGame.timeline.mouseX < 200)
            {
               if(this.scroll_x < this.scroll_rect.width)
               {
                  this.scroll_x += 4;
               }
            }
            else if(NitromeGame.timeline.mouseX > 350)
            {
               if(this.scroll_x > 0)
               {
                  this.scroll_x -= 4;
               }
            }
            if(NitromeGame.timeline.mouseX < 100)
            {
               if(this.scroll_x < this.scroll_rect.width)
               {
                  this.scroll_x += 4;
               }
            }
            else if(NitromeGame.timeline.mouseX > 450)
            {
               if(this.scroll_x > 0)
               {
                  this.scroll_x -= 4;
               }
            }
            if((NitromeGame.timeline.mouseY > 300 || Math.abs(this.last_mc_y - this.mc.y) > 2 && this.last_mc_y < this.mc.y) && this.scroll_y > 0)
            {
               this.scroll_y -= 2;
            }
            else if(NitromeGame.timeline.mouseY < 100 && this.scroll_y < this.scroll_rect.height + 60)
            {
               this.scroll_y += 2;
            }
            else if(this.scroll_y < this.scroll_rect.height)
            {
               this.scroll_y += 2;
            }
            else if(this.scroll_y > this.scroll_rect.height)
            {
               this.scroll_y -= 2;
            }
            this.scroll_target_x = -this.mc.x + this.scroll_rect.x + this.scroll_x;
            this.scroll_target_y = -this.mc.y + this.scroll_rect.y + this.scroll_y;
         }
         this.scrolling();
         this.g.scroller.clipManager();
      }
      
      public function collide(param1:Encounter) : Boolean
      {
         return param1.intersects(this.collision_rect);
      }
      
      public function updateAnimState(param1:MovieClip) : void
      {
         if(!this.ouch)
         {
            if(this.state == RUNNING && this.running)
            {
               if(this.dir == LEFT)
               {
                  if(param1.currentLabel != "run_left")
                  {
                     param1.gotoAndStop("run_left");
                  }
               }
               else if(this.dir == RIGHT)
               {
                  if(param1.currentLabel != "run_right")
                  {
                     param1.gotoAndStop("run_right");
                  }
               }
            }
            else if(this.state == RUNNING && !this.running || this.state == SWINGING && this.swing_floor_count > 0)
            {
               if(this.dir == LEFT)
               {
                  if(this.platform != null && this.collision_rect.x <= this.platform.x + 5 && (!(this.platform.stacked & LEFT) || this.map_x > 0 && this.g.blocks_in_play[this.map_y][this.map_x - 1] == this.g.IN_PLAY))
                  {
                     if(param1.currentLabel != "wait_in_left")
                     {
                        param1.gotoAndStop("wait_in_left");
                     }
                  }
                  else if(param1.currentLabel != "wait_left")
                  {
                     param1.gotoAndStop("wait_left");
                  }
               }
               else if(this.dir == RIGHT)
               {
                  if(this.platform != null && this.collision_rect.x + this.collision_rect.width >= this.platform.x + this.platform.width - 5 && (!(this.platform.stacked & RIGHT) || this.map_x < this.g.scroller.width - 1 && this.g.blocks_in_play[this.map_y][this.map_x + 1] == this.g.IN_PLAY))
                  {
                     if(param1.currentLabel != "wait_in_right")
                     {
                        param1.gotoAndStop("wait_in_right");
                     }
                  }
                  else if(param1.currentLabel != "wait_right")
                  {
                     param1.gotoAndStop("wait_right");
                  }
               }
            }
            else if(this.state == JUMPING && !this.falling)
            {
               if(this.dir == LEFT)
               {
                  if(param1.currentLabel != "jump_left")
                  {
                     param1.gotoAndStop("jump_left");
                  }
               }
               else if(this.dir == RIGHT)
               {
                  if(param1.currentLabel != "jump_right")
                  {
                     param1.gotoAndStop("jump_right");
                  }
               }
            }
            else if(this.state == JUMPING && this.falling && this.wallslide_count == 0)
            {
               if(this.dir == LEFT)
               {
                  if(param1.currentLabel != "fall_left")
                  {
                     param1.gotoAndStop("fall_left");
                  }
               }
               else if(this.dir == RIGHT)
               {
                  if(param1.currentLabel != "fall_right")
                  {
                     param1.gotoAndStop("fall_right");
                  }
               }
            }
            else if(this.state == SWINGING)
            {
               if(this.dir == LEFT)
               {
                  if(param1.currentLabel != "swing_left")
                  {
                     param1.gotoAndStop("swing_left");
                  }
               }
               else if(this.dir == RIGHT)
               {
                  if(param1.currentLabel != "swing_right")
                  {
                     param1.gotoAndStop("swing_right");
                  }
               }
            }
            else if(this.state == JUMPING && this.falling && Boolean(this.wallslide_count))
            {
               if(this.dir == LEFT)
               {
                  if(this.wall_slide_left.alpha < 1)
                  {
                     this.wall_slide_left.alpha += 0.1;
                  }
                  if(param1.currentLabel != "wall_left")
                  {
                     param1.gotoAndStop("wall_left");
                     this.wall_slide_right.alpha = 0;
                  }
               }
               else if(this.dir == RIGHT)
               {
                  if(this.wall_slide_right.alpha < 1)
                  {
                     this.wall_slide_right.alpha += 0.1;
                  }
                  if(param1.currentLabel != "wall_right")
                  {
                     param1.gotoAndStop("wall_right");
                     this.wall_slide_left.alpha = 0;
                  }
               }
            }
            else if(this.state == STEALTH)
            {
               if(param1.currentLabel != "stealth")
               {
                  param1.gotoAndStop("stealth");
               }
            }
         }
         else if(this.dir == LEFT)
         {
            if(param1.currentLabel != "ouch_left")
            {
               param1.gotoAndStop("ouch_left");
            }
         }
         else if(this.dir == RIGHT)
         {
            if(param1.currentLabel != "ouch_right")
            {
               param1.gotoAndStop("ouch_right");
            }
         }
      }
      
      public function debug() : void
      {
         this.g.debug.lineStyle(2,65280);
         this.collision_rect.draw(this.g.debug);
         this.i = 0;
         while(this.i < this.collision_array.length)
         {
            if(isNaN(this.collision_array[this.i]) && this.collision_array[this.i] != null && Boolean(this.collision_array[this.i].block))
            {
               this.collision_array[this.i].debug();
            }
            ++this.i;
         }
      }
      
      override public function toString() : String
      {
         var _loc1_:String = "";
         if(this.state == RUNNING)
         {
            _loc1_ = "RUNNING";
         }
         else if(this.state == JUMPING)
         {
            _loc1_ = "JUMPING";
         }
         else if(this.state == DEAD)
         {
            _loc1_ = "DEAD";
         }
         else if(this.state == SWINGING)
         {
            _loc1_ = "SWINGING";
         }
         else if(this.state == STEALTH)
         {
            _loc1_ = "STEALTH";
         }
         return "(" + (x >> 0) + "," + (y >> 0) + "," + _loc1_ + ")";
      }
      
      public function death() : void
      {
         if(this.g.god_mode || !this.active)
         {
            return;
         }
         this.active = false;
         NitromeGame.sound_manager.playSound("aiiee");
         var _loc1_:MovieClip = new BangBigMC();
         _loc1_.x = this.mc.x;
         _loc1_.y = this.mc.y - (height >> 1);
         this.g.explosion_holder.addChild(_loc1_);
         this.tidyUp();
         this.g.gameOver();
      }
      
      public function addStar(param1:Number, param2:Number, param3:Number, param4:Number) : Star
      {
         var _loc5_:Sprite = new LiveStar();
         this.g.star_holder.addChild(_loc5_);
         var _loc6_:Star = new Star(param1,param2,param3,param4,_loc5_,this.g);
         this.stars.push(_loc6_);
         return _loc6_;
      }
      
      public function resolveCollision(param1:Block) : void
      {
         var _loc4_:Number = NaN;
         var _loc5_:Number = NaN;
         var _loc6_:Number = NaN;
         var _loc7_:Number = NaN;
         var _loc2_:int = param1.sideOf(this.collision_rect.x + (width >> 1),this.collision_rect.y + (height >> 1));
         var _loc3_:Rect = this.collision_rect.intersection(param1);
         if(_loc3_.width < _loc3_.height)
         {
            if(_loc2_ & param1.stacked)
            {
               if(_loc2_ == UP || _loc2_ == DOWN)
               {
                  if(x < param1.x + (scale >> 1))
                  {
                     x = param1.x - (width >> 1);
                     px = x;
                     this.collisions |= RIGHT;
                     if(Boolean(this.keys_pressed == RIGHT) && (Boolean(param1.stacked & UP || y - (height >> 1) > param1.y)) && (Boolean(param1.stacked & DOWN) || Boolean(y < param1.y + param1.height)))
                     {
                        if(this.state == JUMPING && !this.walljump_right)
                        {
                           this.wallslide_count = WALLSLIDE_DELAY;
                        }
                        this.wallslide_block = param1;
                        this.walljump_right = false;
                     }
                  }
                  else
                  {
                     x = param1.x + scale + (width >> 1);
                     px = x;
                     this.collisions |= LEFT;
                     if(Boolean(this.keys_pressed == LEFT) && (Boolean(param1.stacked & UP || y - (height >> 1) > param1.y)) && (Boolean(param1.stacked & DOWN) || Boolean(y < param1.y + param1.height)))
                     {
                        if(this.state == JUMPING && !this.walljump_left)
                        {
                           this.wallslide_count = WALLSLIDE_DELAY;
                        }
                        this.wallslide_block = param1;
                        this.walljump_left = false;
                     }
                  }
               }
               else if(_loc2_ == LEFT || _loc2_ == RIGHT)
               {
                  if(y < param1.y + (scale >> 1))
                  {
                     y = param1.y - (height >> 1);
                     this.collisions |= DOWN;
                  }
                  else
                  {
                     y = param1.y + param1.height + (height >> 1);
                     this.collisions |= UP;
                  }
               }
            }
            else if(!(param1.stacked & LEFT) && x < param1.x + (scale >> 1))
            {
               x = param1.x - (width >> 1);
               px = x;
               this.collisions |= RIGHT;
               if(Boolean(this.keys_pressed == RIGHT) && (Boolean(param1.stacked & UP || y - (height >> 1) > param1.y)) && (Boolean(param1.stacked & DOWN) || Boolean(y < param1.y + param1.height)))
               {
                  if(this.state == JUMPING && !this.walljump_right)
                  {
                     this.wallslide_count = WALLSLIDE_DELAY;
                  }
                  this.wallslide_block = param1;
                  this.walljump_right = false;
               }
            }
            else if(!(param1.stacked & RIGHT))
            {
               x = param1.x + scale + (width >> 1);
               px = x;
               this.collisions |= LEFT;
               if(Boolean(this.keys_pressed == LEFT) && (Boolean(param1.stacked & UP || y - (height >> 1) > param1.y)) && (Boolean(param1.stacked & DOWN) || Boolean(y < param1.y + param1.height)))
               {
                  if(this.state == JUMPING && !this.walljump_left)
                  {
                     this.wallslide_count = WALLSLIDE_DELAY;
                  }
                  this.wallslide_block = param1;
                  this.walljump_left = false;
               }
            }
            else if(y < param1.y + (scale >> 1))
            {
               y = param1.y - (height >> 1);
               this.collisions |= DOWN;
            }
            else
            {
               y = param1.y + param1.height + (height >> 1);
               this.collisions |= UP;
            }
         }
         else if(_loc3_.height < _loc3_.width)
         {
            if(_loc2_ & param1.stacked)
            {
               if(_loc2_ == UP || _loc2_ == DOWN)
               {
                  if(x < param1.x + (scale >> 1))
                  {
                     x = param1.x - (width >> 1);
                     px = x;
                     this.collisions |= RIGHT;
                     if(Boolean(this.keys_pressed == RIGHT) && (Boolean(param1.stacked & UP || y - (height >> 1) > param1.y)) && (Boolean(param1.stacked & DOWN) || Boolean(y < param1.y + param1.height)))
                     {
                        if(this.state == JUMPING && !this.walljump_right)
                        {
                           this.wallslide_count = WALLSLIDE_DELAY;
                        }
                        this.wallslide_block = param1;
                        this.walljump_right = false;
                     }
                  }
                  else
                  {
                     x = param1.x + scale + (width >> 1);
                     px = x;
                     this.collisions |= LEFT;
                     if(Boolean(this.keys_pressed == LEFT) && (Boolean(param1.stacked & UP || y - (height >> 1) > param1.y)) && (Boolean(param1.stacked & DOWN) || Boolean(y < param1.y + param1.height)))
                     {
                        if(this.state == JUMPING && !this.walljump_left)
                        {
                           this.wallslide_count = WALLSLIDE_DELAY;
                        }
                        this.wallslide_block = param1;
                        this.walljump_left = false;
                     }
                  }
               }
               else if(_loc2_ == LEFT || _loc2_ == RIGHT)
               {
                  if(y < param1.y + (scale >> 1))
                  {
                     y = param1.y - (height >> 1);
                     this.collisions |= DOWN;
                  }
                  else
                  {
                     y = param1.y + param1.height + (height >> 1);
                     this.collisions |= UP;
                  }
               }
            }
            else if(y < param1.y + (scale >> 1))
            {
               y = param1.y - (height >> 1);
               this.collisions |= DOWN;
               if(!(Boolean(this.state & JUMPING) && !this.falling || this.state == SWINGING))
               {
                  this.platform = param1;
                  this.state = RUNNING;
                  this.falling = false;
               }
            }
            else
            {
               y = param1.y + scale + (height >> 1);
               this.collisions |= UP;
            }
         }
         else if(_loc3_.width == _loc3_.height)
         {
            _loc4_ = param1.x + param1.width;
            _loc5_ = param1.y + param1.height;
            _loc6_ = x;
            _loc7_ = y - height;
            if(_loc6_ > _loc4_ && _loc7_ > _loc5_)
            {
               if(param1.stacked & Rect.RIGHT)
               {
                  y = param1.y + scale + (height >> 1);
                  this.collisions |= UP;
               }
               else if(param1.stacked & DOWN)
               {
                  x = param1.x + scale + (width >> 1);
                  px = x;
                  this.collisions |= RIGHT;
                  if(Boolean(this.keys_pressed == RIGHT) && (Boolean(param1.stacked & UP || y - (height >> 1) > param1.y)) && (Boolean(param1.stacked & DOWN) || Boolean(y < param1.y + param1.height)))
                  {
                     if(this.state == JUMPING && !this.walljump_right)
                     {
                        this.wallslide_count = WALLSLIDE_DELAY;
                     }
                     this.wallslide_block = param1;
                     this.walljump_right = false;
                  }
               }
               else
               {
                  x = param1.x + scale + (width >> 1);
                  px = x;
                  this.collisions |= RIGHT;
                  if(Boolean(this.keys_pressed == RIGHT) && (Boolean(param1.stacked & UP || y - (height >> 1) > param1.y)) && (Boolean(param1.stacked & DOWN) || Boolean(y < param1.y + param1.height)))
                  {
                     if(this.state == JUMPING && !this.walljump_right)
                     {
                        this.wallslide_count = WALLSLIDE_DELAY;
                     }
                     this.wallslide_block = param1;
                     this.walljump_right = false;
                  }
               }
            }
            else if(_loc6_ < _loc4_ && _loc7_ > _loc5_)
            {
               if(param1.stacked & LEFT)
               {
                  y = param1.y + param1.height + (height >> 1);
                  this.collisions |= UP;
               }
               else if(param1.stacked & UP)
               {
                  x = param1.x - (width >> 1);
                  px = x;
                  this.collisions |= LEFT;
                  if(Boolean(this.keys_pressed == LEFT) && (Boolean(param1.stacked & UP || y - (height >> 1) > param1.y)) && (Boolean(param1.stacked & DOWN) || Boolean(y < param1.y + param1.height)))
                  {
                     if(this.state == JUMPING && !this.walljump_left)
                     {
                        this.wallslide_count = WALLSLIDE_DELAY;
                     }
                     this.wallslide_block = param1;
                     this.walljump_left = false;
                  }
               }
               else
               {
                  x = param1.x - (width >> 1);
                  px = x;
                  this.collisions |= LEFT;
                  if(Boolean(this.keys_pressed == LEFT) && (Boolean(param1.stacked & UP || y - (height >> 1) > param1.y)) && (Boolean(param1.stacked & DOWN) || Boolean(y < param1.y + param1.height)))
                  {
                     if(this.state == JUMPING && !this.walljump_left)
                     {
                        this.wallslide_count = WALLSLIDE_DELAY;
                     }
                     this.wallslide_block = param1;
                     this.walljump_left = false;
                  }
               }
            }
            else if(_loc6_ < _loc4_ && _loc7_ < _loc5_)
            {
               if(param1.stacked & LEFT)
               {
                  y = param1.y - (height >> 1);
                  this.collisions |= DOWN;
               }
               else if(param1.stacked & DOWN)
               {
                  x = param1.x - (width >> 1);
                  px = x;
                  this.collisions |= LEFT;
                  if(Boolean(this.keys_pressed == LEFT) && (Boolean(param1.stacked & UP || y - (height >> 1) > param1.y)) && (Boolean(param1.stacked & DOWN) || Boolean(y < param1.y + param1.height)))
                  {
                     if(this.state == JUMPING && !this.walljump_left)
                     {
                        this.wallslide_count = WALLSLIDE_DELAY;
                     }
                     this.wallslide_block = param1;
                     this.walljump_left = false;
                  }
               }
               else
               {
                  x = param1.x - (width >> 1);
                  px = x;
                  y = param1.y - (height >> 1);
                  this.collisions |= LEFT;
                  if(Boolean(this.keys_pressed == LEFT) && (Boolean(param1.stacked & UP || y - (height >> 1) > param1.y)) && (Boolean(param1.stacked & DOWN) || Boolean(y < param1.y + param1.height)))
                  {
                     if(this.state == JUMPING && !this.walljump_left)
                     {
                        this.wallslide_count = WALLSLIDE_DELAY;
                     }
                     this.wallslide_block = param1;
                     this.walljump_left = false;
                  }
                  this.collisions |= DOWN;
                  if(!(Boolean(this.state & JUMPING) && !this.falling || this.state == SWINGING))
                  {
                     this.platform = param1;
                     this.state = RUNNING;
                     this.falling = false;
                  }
               }
            }
            else if(_loc6_ > _loc4_ && _loc7_ < _loc5_)
            {
               if(param1.stacked & RIGHT)
               {
                  y = param1.y - (height >> 1);
                  this.collisions |= DOWN;
               }
               else if(param1.stacked & DOWN)
               {
                  x = param1.x + scale + (width >> 1);
                  px = x;
                  this.collisions |= RIGHT;
                  if(Boolean(this.keys_pressed == RIGHT) && (Boolean(param1.stacked & UP || y - (height >> 1) > param1.y)) && (Boolean(param1.stacked & DOWN) || Boolean(y < param1.y + param1.height)))
                  {
                     if(this.state == JUMPING && !this.walljump_right)
                     {
                        this.wallslide_count = WALLSLIDE_DELAY;
                     }
                     this.wallslide_block = param1;
                     this.walljump_right = false;
                  }
               }
               else
               {
                  x = param1.x + scale + (width >> 1);
                  px = x;
                  y = param1.y + (height >> 1);
                  this.collisions |= RIGHT;
                  if(Boolean(this.keys_pressed == RIGHT) && (Boolean(param1.stacked & UP || y - (height >> 1) > param1.y)) && (Boolean(param1.stacked & DOWN) || Boolean(y < param1.y + param1.height)))
                  {
                     if(this.state == JUMPING && !this.walljump_right)
                     {
                        this.wallslide_count = WALLSLIDE_DELAY;
                     }
                     this.wallslide_block = param1;
                     this.walljump_right = false;
                  }
                  this.collisions |= DOWN;
                  if(!(Boolean(this.state & JUMPING) && !this.falling || this.state == SWINGING))
                  {
                     this.platform = param1;
                     this.state = RUNNING;
                     this.falling = false;
                  }
               }
            }
         }
         this.updateCollisionRect();
      }
      
      public function levelComplete() : void
      {
         if(!this.active || this.level_completed)
         {
            return;
         }
         this.level_completed = true;
      }
      
      public function updateStars() : void
      {
         if(this.stars.length >= NUM_STARS)
         {
            this.stars[0].kill();
            this.stars.shift();
         }
         this.i = 0;
         while(this.i < this.stars.length)
         {
            this.stars[this.i].main();
            if(this.stars[this.i].dead)
            {
               this.stars.splice(this.i,1);
               --this.i;
            }
            ++this.i;
         }
      }
      
      public function checkKeys() : void
      {
         var _loc1_:MovieClip = null;
         var _loc2_:Sprite = null;
         this.keys_pressed = 0;
         if(this.state == RUNNING)
         {
            this.running = false;
            if((Key.isDown(Keyboard.LEFT) || Key.isDown(Key.A)) && !(Key.isDown(Keyboard.RIGHT) || Key.isDown(Key.D)))
            {
               this.damping_x = DAMPING_X;
               px += SPEED;
               this.dir = LEFT;
               this.running = true;
               this.keys_pressed = LEFT;
            }
            if((Key.isDown(Keyboard.RIGHT) || Key.isDown(Key.D)) && !(Key.isDown(Keyboard.LEFT) || Key.isDown(Key.A)))
            {
               this.damping_x = DAMPING_X;
               px -= SPEED;
               this.dir = RIGHT;
               this.running = true;
               this.keys_pressed = RIGHT;
            }
            if((Key.isDown(Keyboard.UP) || Key.isDown(Key.W)) && !this.jump_pressed)
            {
               this.jump_pressed = true;
               this.state = JUMPING;
               this.jump_count = JUMP_DELAY;
               this.jump_frame_count = JUMP_FRAME_DELAY;
               py = y + this.jump_count;
               this.jump_count -= JUMP_DECAY;
               this.platform = null;
               _loc1_ = new JumpMC();
               _loc1_.x = this.mc.x;
               _loc1_.y = this.mc.y;
               this.g.effect_holder.addChild(_loc1_);
               NitromeGame.sound_manager.playSound("jump");
            }
            else if(this.g.alert_state == this.g.INACTIVE && !this.ouch && !this.hurt && !this.g.mouse_pressed && !(Key.isDown(Keyboard.RIGHT) || Key.isDown(Key.D) || Key.isDown(Keyboard.LEFT) || Key.isDown(Key.A)) && (Key.isDown(Keyboard.DOWN) || Key.isDown(Key.S)))
            {
               this.state = STEALTH;
               this.stealth_pressed = true;
               this.dir == LEFT;
               NitromeGame.sound_manager.playSound("wom");
            }
         }
         else if(this.state == JUMPING)
         {
            if(this.walljump_left || this.walljump_right)
            {
               if(this.walljump_left)
               {
                  px += SPEED;
                  this.dir = LEFT;
               }
               if(this.walljump_right)
               {
                  px -= SPEED;
                  this.dir = RIGHT;
               }
            }
            else
            {
               if(this.wallslide_collisions & RIGHT)
               {
                  this.dir = RIGHT;
               }
               else if(this.wallslide_collisions & LEFT)
               {
                  this.dir = LEFT;
               }
               if(this.wallslide_count)
               {
                  this.jump_pressed = false;
               }
               if((Key.isDown(Keyboard.LEFT) || Key.isDown(Key.A)) && !(Key.isDown(Keyboard.RIGHT) || Key.isDown(Key.D)))
               {
                  this.damping_x = DAMPING_X;
                  px += SPEED;
                  this.dir = LEFT;
                  this.keys_pressed = LEFT;
               }
               if((Key.isDown(Keyboard.RIGHT) || Key.isDown(Key.D)) && !(Key.isDown(Keyboard.LEFT) || Key.isDown(Key.A)))
               {
                  this.damping_x = DAMPING_X;
                  px -= SPEED;
                  this.dir = RIGHT;
                  this.keys_pressed = RIGHT;
               }
            }
            if(this.jump_frame_count > 0 || (Key.isDown(Keyboard.UP) || Key.isDown(Key.W)) && !this.falling && this.jump_count > 0 && this.jump_pressed)
            {
               --this.jump_frame_count;
               py += this.jump_count;
               this.jump_count -= JUMP_DECAY;
            }
            if(this.wallslide_count > 0 && !this.jump_pressed && (Boolean(!(Key.isDown(Keyboard.RIGHT) || Key.isDown(Key.D))) && (Boolean((Key.isDown(Keyboard.LEFT) || Key.isDown(Key.A)) && this.wallslide_collisions & RIGHT)) || Boolean(!(Key.isDown(Keyboard.LEFT) || Key.isDown(Key.A)) && (Key.isDown(Keyboard.RIGHT) || Key.isDown(Key.D))) && Boolean(this.wallslide_collisions & LEFT)))
            {
               this.jump_pressed = true;
               this.falling = false;
               this.state = JUMPING;
               this.jump_count = JUMP_DELAY;
               this.jump_frame_count = JUMP_FRAME_DELAY;
               py = y + this.jump_count;
               this.jump_count -= JUMP_DECAY;
               this.platform = null;
               this.wallslide_count = 0;
               this.wallslide_block = null;
               if(this.wallslide_collisions & LEFT)
               {
                  this.walljump_right = true;
               }
               if(this.wallslide_collisions & RIGHT)
               {
                  this.walljump_left = true;
               }
               NitromeGame.sound_manager.playSound("jump");
            }
            if(!this.falling)
            {
               this.walljump_left = this.walljump_right = false;
            }
         }
         else if(this.state == SWINGING)
         {
            if(this.collisions == 0 && this.rope_end.b.y > this.rope_end.a.y)
            {
               if(x < this.rope_end.a.x)
               {
                  if(Key.isDown(Keyboard.RIGHT) || Key.isDown(Key.D))
                  {
                     px += this.rope_end.rx * this.swing_kick;
                     py += this.rope_end.ry * this.swing_kick;
                  }
               }
               else if(x > this.rope_end.a.x)
               {
                  if(Key.isDown(Keyboard.LEFT) || Key.isDown(Key.A))
                  {
                     px += this.rope_end.lx * this.swing_kick;
                     py += this.rope_end.ly * this.swing_kick;
                  }
               }
               else if(x == this.rope_end.a.x)
               {
                  if(Key.isDown(Keyboard.RIGHT) || Key.isDown(Key.D))
                  {
                     px += this.rope_end.rx * this.swing_kick;
                     py += this.rope_end.ry * this.swing_kick;
                  }
                  else if(Key.isDown(Keyboard.LEFT) || Key.isDown(Key.A))
                  {
                     px += this.rope_end.lx * this.swing_kick;
                     py += this.rope_end.ly * this.swing_kick;
                  }
               }
            }
            if(this.lockrope && (Key.isDown(Keyboard.UP) || Key.isDown(Key.W)) && !(this.collisions & UP) && this.rope_end.len > height)
            {
               this.i = 0;
               while(this.i < this.rope.length)
               {
                  this.rope[this.i].rest_len -= this.rope_speed;
                  ++this.i;
               }
               this.total_rope_length -= this.rope_speed;
               if(this.rope_speed < MAX_ROPE_SPEED && this.total_rope_length > 100)
               {
                  this.rope_speed += (MAX_ROPE_SPEED - this.rope_speed) * 0.1;
               }
               else if(this.rope_speed > MIN_ROPE_SPEED)
               {
                  this.rope_speed += (MIN_ROPE_SPEED - this.rope_speed) * 0.1;
               }
            }
            else if(this.rope_end.b.y > this.rope_end.a.y && this.total_rope_length < MAX_ROPE_LENGTH && (Key.isDown(Keyboard.DOWN) || Key.isDown(Key.S)) && !(this.collisions & DOWN) && this.extend_rope_off_count == 0 && !(this.rope_end.b.x > this.rope_end.a.x && Boolean(this.collisions & RIGHT) || this.rope_end.b.x < this.rope_end.a.x && Boolean(this.collisions & LEFT)))
            {
               this.i = 0;
               while(this.i < this.rope.length)
               {
                  this.rope[this.i].rest_len += this.rope_speed;
                  ++this.i;
               }
               this.total_rope_length += this.rope_speed;
               if(this.rope_speed < MAX_ROPE_SPEED && this.total_rope_length < MAX_ROPE_LENGTH - 100)
               {
                  this.rope_speed += (MAX_ROPE_SPEED - this.rope_speed) * 0.1;
               }
               else if(this.rope_speed > MIN_ROPE_SPEED)
               {
                  this.rope_speed += (MIN_ROPE_SPEED - this.rope_speed) * 0.1;
               }
            }
            else if(Boolean((Key.isDown(Keyboard.UP) || Key.isDown(Key.W)) && !(this.collisions & UP)) && (Boolean(this.collisions & LEFT || this.collisions & RIGHT)) && this.rope_end.len <= height)
            {
               this.rope_end = null;
               this.rope = new Array();
               this.anchor = null;
               this.falling = false;
               this.jump_pressed = true;
               this.state = JUMPING;
               this.jump_count = JUMP_DELAY;
               this.jump_frame_count = JUMP_FRAME_DELAY;
               py = y + this.jump_count;
               this.jump_count -= JUMP_DECAY;
               NitromeGame.sound_manager.playSound("jump");
               this.platform = null;
            }
            else
            {
               this.rope_speed = MIN_ROPE_SPEED;
            }
         }
         else if(this.state == STEALTH)
         {
         }
         if(!(Key.isDown(Keyboard.UP) || Key.isDown(Key.W) || this.walljump_left || this.walljump_right))
         {
            this.jump_pressed = false;
         }
         if(!(Key.isDown(Keyboard.DOWN) || Key.isDown(Key.S)))
         {
            this.stealth_pressed = false;
            if(this.state == STEALTH)
            {
               this.state = RUNNING;
            }
         }
         if(this.firing_state == 0 && this.state != STEALTH && this.g.mouse_pressed && !this.ouch)
         {
            this.firing_state = READY;
            this.vx = this.g.canvas.mouseX - x;
            this.vy = this.g.canvas.mouseY - y;
            this.dist = Math.sqrt(this.vx * this.vx + this.vy * this.vy);
            this.dx = this.vx / this.dist;
            this.dy = this.vy / this.dist;
            this.ready_count = READY_DELAY;
         }
         else if(this.firing_state == READY)
         {
            if(--this.ready_count <= 0)
            {
               _loc2_ = new LiveStar();
               this.g.star_holder.addChild(_loc2_);
               this.anchor = new RopeAnchor(x,y,this.dx,this.dy,_loc2_,this.g);
               this.rope_alpha = 0;
               this.lockrope = false;
               this.firing_state = THROW;
               this.throw_count = THROW_DELAY;
            }
         }
         else if(this.firing_state == THROW && !this.g.mouse_pressed)
         {
            if(--this.throw_count <= 0)
            {
               this.firing_state = 0;
            }
         }
         else if(this.anchor == null)
         {
            --this.throw_count;
         }
         if(this.ouch)
         {
            this.g.mouse_pressed = false;
         }
         if(!this.g.mouse_pressed)
         {
            if(this.anchor != null && this.anchor.active)
            {
               this.anchor.convertToStar();
            }
         }
      }
      
      public function collision() : void
      {
         if(this.map_rect.x + (this.map_rect.width - 1) < x + (width >> 1))
         {
            x = px = -(width >> 1) + this.map_rect.x + (this.map_rect.width - 1);
         }
         if(this.map_rect.y + (this.map_rect.height - 1) < y)
         {
            this.death();
            return;
         }
         if(this.map_rect.x >= x - (width >> 1))
         {
            x = px = this.map_rect.x + (width >> 1);
         }
         if(this.map_rect.y >= y - (height >> 1))
         {
            y = py = this.map_rect.y + (height >> 1);
         }
         this.map_x = (x - (width >> 1)) * SCALE >> 0;
         this.map_y = (y - (height >> 1)) * SCALE >> 0;
         if(this.map_y >= this.g.scroller.height - 1)
         {
            this.map_y = this.g.scroller.height - 2;
         }
         this.collision_array[0] = this.g.block_map[this.map_y][this.map_x];
         this.collision_array[1] = this.g.block_map[this.map_y][this.map_x + 1];
         this.collision_array[2] = this.g.block_map[this.map_y + 1][this.map_x];
         this.collision_array[3] = this.g.block_map[this.map_y + 1][this.map_x + 1];
         this.i = 0;
         while(this.i < this.collision_array.length)
         {
            if(isNaN(this.collision_array[this.i]) && this.collision_array[this.i] != null && Boolean(this.collision_array[this.i].block))
            {
               this.block = this.collision_array[this.i].b;
               if(this.block.intersects(this.collision_rect))
               {
                  this.resolveCollision(this.block);
               }
            }
            ++this.i;
         }
         if(this.platform != null || !this.falling)
         {
            this.wallslide_count = 0;
            this.wallslide_collisions = 0;
         }
         else if(this.collisions > 0)
         {
            this.wallslide_collisions = this.collisions;
            if(this.collisions & DOWN)
            {
               this.extend_rope_off_count = EXTEND_ROPE_OFF_DELAY;
            }
         }
         if(this.state == SWINGING && Boolean(this.collisions & DOWN))
         {
            this.swing_floor_count = SWING_FLOOR_DELAY;
         }
         else if(this.state == SWINGING)
         {
            --this.swing_floor_count;
         }
      }
      
      public function stealthScreenGrab() : void
      {
         this.mc.visible = false;
         this.left_arm.visible = false;
         this.right_arm.visible = false;
         this.stealth_bitmap.visible = false;
         this.stealth_outline.visible = false;
         this.eye_glow.visible = false;
         NitromeGame.timeline.loading_clip.visible = false;
         this.point = Util.localToLocal(this.point,this.mc,NitromeGame.timeline);
         this.stealth_matrix.tx = -this.point.x + this.stealth_bitmap.width * 0.5;
         this.stealth_matrix.ty = -this.point.y + this.stealth_bitmap.height;
         this.stealth_bitmapdata.draw(NitromeGame.timeline,this.stealth_matrix,null,null,this.stealth_rect);
         this.mc.visible = true;
         this.stealth_bitmap.visible = true;
         this.stealth_outline.visible = true;
         this.eye_glow.visible = true;
         NitromeGame.timeline.loading_clip.visible = true;
      }
      
      public function updateTrails() : void
      {
         if(this.mc.body != null)
         {
            if(this.dir == LEFT)
            {
               this.point = Util.localToLocal(this.point,this.mc.body.left_eye,this.g.canvas);
               this.eye_trail_left.move(this.point.x,this.point.y);
               this.eye_trail_left.main();
               this.point = Util.localToLocal(this.point,this.mc.body.right_eye,this.g.canvas);
               this.eye_trail_right.move(this.point.x,this.point.y);
               this.eye_trail_right.main();
            }
            else if(this.dir == RIGHT)
            {
               this.point = Util.localToLocal(this.point,this.mc.body.right_eye,this.g.canvas);
               this.eye_trail_left.move(this.point.x,this.point.y);
               this.eye_trail_left.main();
               this.point = Util.localToLocal(this.point,this.mc.body.left_eye,this.g.canvas);
               this.eye_trail_right.move(this.point.x,this.point.y);
               this.eye_trail_right.main();
            }
         }
      }
      
      public function updateRope() : void
      {
         var _loc1_:int = 0;
         var _loc2_:Dot = null;
         var _loc3_:int = 0;
         var _loc4_:int = 0;
         var _loc5_:Number = NaN;
         var _loc6_:Rope = null;
         var _loc7_:Number = NaN;
         var _loc8_:Number = NaN;
         if(this.anchor != null)
         {
            this.anchor.main();
            if(this.anchor != null && this.anchor.locked && this.anchor.active)
            {
               if(this.lockrope)
               {
                  this.rope_end.updateSpring();
               }
               else
               {
                  this.rope_end.updateLine();
               }
               this.rope_end.a.pin();
               this.map_x = x * SCALE >> 0;
               this.map_y = y * SCALE >> 0;
               if(this.map_y >= this.g.scroller.height)
               {
                  return;
               }
               if(isNaN(this.g.block_map[this.map_y][this.map_x]) && this.g.block_map[this.map_y][this.map_x] != null && Boolean(this.g.block_map[this.map_y][this.map_x].block))
               {
                  this.resolveCollision(this.g.block_map[this.map_y][this.map_x].b);
                  this.rope_end.updateLine();
               }
               if(!this.lockrope)
               {
                  if(this.rope_end.b.y <= this.rope_end.a.y)
                  {
                     this.shot_below = true;
                  }
                  if(Boolean(this.collisions & DOWN) && this.rope_end.b.y <= this.rope_end.a.y)
                  {
                     this.rope_end.rest_len = this.rope_end.len;
                  }
                  if(Boolean(this.collisions & DOWN) || this.rope_end.b.y > this.rope_end.a.y)
                  {
                     this.lockrope = true;
                     if(this.shot_below)
                     {
                        this.rope_end.rest_len = this.rope_end.len;
                     }
                     this.shot_below = false;
                  }
               }
               if(this.rope_end.stiffness != 0.5 && (this.rope_end.len < this.rope_end_length || this.rope_end.len < height) && y > this.rope_end.a.y)
               {
                  this.rope_end.stiffness = 0.5;
               }
               this.bc = RayCast.ropeCast(this.rope_end,this.g.block_map);
               if(this.bc != null)
               {
                  _loc1_ = 0;
                  while(_loc1_ < 100)
                  {
                     if(this.bc == null)
                     {
                        break;
                     }
                     _loc3_ = 0;
                     _loc4_ = 0;
                     if(this.rope_end.from)
                     {
                        if(this.rope_end.block == this.bc.block)
                        {
                           if(this.rope_end.from == Rope.UP_LEFT)
                           {
                              if(this.bc.exit_side == RIGHT)
                              {
                                 this.bc.access_side = UP;
                              }
                              else if(this.bc.exit_side == DOWN)
                              {
                                 this.bc.access_side = LEFT;
                              }
                           }
                           else if(this.rope_end.from == Rope.UP_RIGHT)
                           {
                              if(this.bc.exit_side == LEFT)
                              {
                                 this.bc.access_side = UP;
                              }
                              else if(this.bc.exit_side == DOWN)
                              {
                                 this.bc.access_side = RIGHT;
                              }
                           }
                           else if(this.rope_end.from == Rope.DOWN_RIGHT)
                           {
                              if(this.bc.exit_side == LEFT)
                              {
                                 this.bc.access_side = DOWN;
                              }
                              else if(this.bc.exit_side == UP)
                              {
                                 this.bc.access_side = RIGHT;
                              }
                           }
                           else if(this.rope_end.from == Rope.DOWN_LEFT)
                           {
                              if(this.bc.exit_side == RIGHT)
                              {
                                 this.bc.access_side = DOWN;
                              }
                              else if(this.bc.exit_side == UP)
                              {
                                 this.bc.access_side = LEFT;
                              }
                           }
                        }
                     }
                     if(this.bc.access_side == UP)
                     {
                        if(this.bc.exit_side == RIGHT)
                        {
                           this.i = 0;
                           while(this.i < 1000)
                           {
                              if(!(this.bc.block.stacked & RIGHT))
                              {
                                 break;
                              }
                              ++this.bc.map_x;
                              this.bc.block = this.g.block_map[this.bc.map_y][this.bc.map_x].b;
                              ++this.i;
                           }
                           _loc2_ = new Dot(this.bc.block.x + scale,this.bc.block.y);
                           _loc3_ = RIGHT;
                           _loc4_ = Rope.UP_RIGHT;
                        }
                        else if(this.bc.exit_side == LEFT)
                        {
                           this.i = 0;
                           while(this.i < 1000)
                           {
                              if(!(this.bc.block.stacked & LEFT))
                              {
                                 break;
                              }
                              --this.bc.map_x;
                              this.bc.block = this.g.block_map[this.bc.map_y][this.bc.map_x].b;
                              ++this.i;
                           }
                           _loc2_ = new Dot(this.bc.block.x - 1,this.bc.block.y);
                           _loc3_ = LEFT;
                           _loc4_ = Rope.UP_LEFT;
                        }
                        else if(this.bc.exit_side == DOWN)
                        {
                           if(px > x)
                           {
                              _loc2_ = new Dot(this.bc.block.x + scale,this.bc.block.y);
                              _loc3_ = RIGHT;
                              _loc4_ = Rope.UP_RIGHT;
                           }
                           else if(px < x)
                           {
                              _loc2_ = new Dot(this.bc.block.x - 1,this.bc.block.y);
                              _loc3_ = LEFT;
                              _loc4_ = Rope.UP_LEFT;
                           }
                           else if(px == 0)
                           {
                              if(this.bc.ax > this.bc.block.x + scale >> 1)
                              {
                                 _loc2_ = new Dot(this.bc.block.x + scale,this.bc.block.y);
                                 _loc3_ = RIGHT;
                                 _loc4_ = Rope.UP_RIGHT;
                              }
                              else
                              {
                                 _loc2_ = new Dot(this.bc.block.x - 1,this.bc.block.y);
                                 _loc3_ = LEFT;
                                 _loc4_ = Rope.UP_LEFT;
                              }
                           }
                        }
                     }
                     else if(this.bc.access_side == RIGHT)
                     {
                        if(this.bc.exit_side == DOWN)
                        {
                           this.i = 0;
                           while(this.i < 1000)
                           {
                              if(!(this.bc.block.stacked & DOWN))
                              {
                                 break;
                              }
                              ++this.bc.map_y;
                              this.bc.block = this.g.block_map[this.bc.map_y][this.bc.map_x].b;
                              ++this.i;
                           }
                           _loc2_ = new Dot(this.bc.block.x + scale,this.bc.block.y + scale);
                           _loc3_ = RIGHT;
                           _loc4_ = Rope.DOWN_RIGHT;
                        }
                        else if(this.bc.exit_side == UP)
                        {
                           this.i = 0;
                           while(this.i < 1000)
                           {
                              if(!(this.bc.block.stacked & UP))
                              {
                                 break;
                              }
                              --this.bc.map_y;
                              this.bc.block = this.g.block_map[this.bc.map_y][this.bc.map_x].b;
                              ++this.i;
                           }
                           _loc2_ = new Dot(this.bc.block.x + scale,this.bc.block.y);
                           _loc3_ = LEFT;
                           _loc4_ = Rope.UP_RIGHT;
                        }
                        else if(this.bc.exit_side == LEFT)
                        {
                           if(py > y)
                           {
                              _loc2_ = new Dot(this.bc.block.x + scale,this.bc.block.y + scale);
                              _loc3_ = RIGHT;
                              _loc4_ = Rope.DOWN_RIGHT;
                           }
                           else if(py < y)
                           {
                              _loc2_ = new Dot(this.bc.block.x + scale,this.bc.block.y);
                              _loc3_ = LEFT;
                              _loc4_ = Rope.UP_RIGHT;
                           }
                           else if(py == 0)
                           {
                              if(this.bc.ay > this.bc.block.y + scale >> 1)
                              {
                                 _loc2_ = new Dot(this.bc.block.x + scale,this.bc.block.y + scale);
                                 _loc3_ = RIGHT;
                                 _loc4_ = Rope.DOWN_RIGHT;
                              }
                              else
                              {
                                 _loc2_ = new Dot(this.bc.block.x + scale,this.bc.block.y);
                                 _loc3_ = LEFT;
                                 _loc4_ = Rope.UP_RIGHT;
                              }
                           }
                        }
                     }
                     else if(this.bc.access_side == DOWN)
                     {
                        if(this.bc.exit_side == RIGHT)
                        {
                           this.i = 0;
                           while(this.i < 1000)
                           {
                              if(!(this.bc.block.stacked & RIGHT))
                              {
                                 break;
                              }
                              ++this.bc.map_x;
                              this.bc.block = this.g.block_map[this.bc.map_y][this.bc.map_x].b;
                              ++this.i;
                           }
                           _loc2_ = new Dot(this.bc.block.x + scale,this.bc.block.y + scale);
                           _loc3_ = LEFT;
                           _loc4_ = Rope.DOWN_RIGHT;
                        }
                        else if(this.bc.exit_side == LEFT)
                        {
                           this.i = 0;
                           while(this.i < 1000)
                           {
                              if(!(this.bc.block.stacked & LEFT))
                              {
                                 break;
                              }
                              --this.bc.map_x;
                              this.bc.block = this.g.block_map[this.bc.map_y][this.bc.map_x].b;
                              ++this.i;
                           }
                           _loc2_ = new Dot(this.bc.block.x - 1,this.bc.block.y + scale);
                           _loc3_ = RIGHT;
                           _loc4_ = Rope.DOWN_LEFT;
                        }
                        else if(this.bc.exit_side == UP)
                        {
                           if(px > x)
                           {
                              _loc2_ = new Dot(this.bc.block.x + scale,this.bc.block.y + scale);
                              _loc3_ = LEFT;
                              _loc4_ = Rope.DOWN_RIGHT;
                           }
                           else if(px < x)
                           {
                              _loc2_ = new Dot(this.bc.block.x - 1,this.bc.block.y + scale);
                              _loc3_ = RIGHT;
                              _loc4_ = Rope.DOWN_LEFT;
                           }
                           else if(px == 0)
                           {
                              if(this.bc.ax > this.bc.block.x + scale >> 1)
                              {
                                 _loc2_ = new Dot(this.bc.block.x - 1,this.bc.block.y + scale);
                                 _loc3_ = LEFT;
                                 _loc4_ = Rope.DOWN_LEFT;
                              }
                              else
                              {
                                 _loc2_ = new Dot(this.bc.block.x + scale,this.bc.block.y + scale);
                                 _loc3_ = RIGHT;
                                 _loc4_ = Rope.DOWN_RIGHT;
                              }
                           }
                        }
                     }
                     else if(this.bc.access_side == LEFT)
                     {
                        if(this.bc.exit_side == DOWN)
                        {
                           this.i = 0;
                           while(this.i < 1000)
                           {
                              if(!(this.bc.block.stacked & DOWN))
                              {
                                 break;
                              }
                              ++this.bc.map_y;
                              this.bc.block = this.g.block_map[this.bc.map_y][this.bc.map_x].b;
                              ++this.i;
                           }
                           _loc2_ = new Dot(this.bc.block.x - 1,this.bc.block.y + scale);
                           _loc3_ = LEFT;
                           _loc4_ = Rope.DOWN_LEFT;
                        }
                        else if(this.bc.exit_side == UP)
                        {
                           this.i = 0;
                           while(this.i < 1000)
                           {
                              if(!(this.bc.block.stacked & UP))
                              {
                                 break;
                              }
                              --this.bc.map_y;
                              this.bc.block = this.g.block_map[this.bc.map_y][this.bc.map_x].b;
                              ++this.i;
                           }
                           _loc2_ = new Dot(this.bc.block.x - 1,this.bc.block.y);
                           _loc3_ = RIGHT;
                           _loc4_ = Rope.UP_LEFT;
                        }
                        else if(this.bc.exit_side == RIGHT)
                        {
                           if(py > y)
                           {
                              _loc2_ = new Dot(this.bc.block.x - 1,this.bc.block.y + scale);
                              _loc3_ = LEFT;
                              _loc4_ = Rope.DOWN_LEFT;
                           }
                           else if(py < y)
                           {
                              _loc2_ = new Dot(this.bc.block.x - 1,this.bc.block.y);
                              _loc3_ = RIGHT;
                              _loc4_ = Rope.UP_LEFT;
                           }
                           else if(py == 0)
                           {
                              if(this.bc.ay > this.bc.block.y + scale >> 1)
                              {
                                 _loc2_ = new Dot(this.bc.block.x - 1,this.bc.block.y + scale);
                                 _loc3_ = LEFT;
                                 _loc4_ = Rope.DOWN_LEFT;
                              }
                              else
                              {
                                 _loc2_ = new Dot(this.bc.block.x - 1,this.bc.block.y);
                                 _loc3_ = RIGHT;
                                 _loc4_ = Rope.UP_LEFT;
                              }
                           }
                        }
                     }
                     if(_loc2_ != null)
                     {
                        _loc5_ = this.rope_end.rest_len;
                        this.rope_end.b = _loc2_;
                        this.rope_end.updateLine();
                        if(_loc3_ == RIGHT)
                        {
                           this.rope_end.unwrap_x = this.rope_end.lx;
                           this.rope_end.unwrap_y = this.rope_end.ly;
                        }
                        else
                        {
                           this.rope_end.unwrap_x = this.rope_end.rx;
                           this.rope_end.unwrap_y = this.rope_end.ry;
                        }
                        _loc6_ = new Rope(_loc2_,this);
                        this.rope_end = _loc6_;
                        this.rope_end.from = _loc4_;
                        this.rope_end.block = this.bc.block;
                        this.rope.push(this.rope_end);
                     }
                     this.bc = RayCast.ropeCast(this.rope_end,this.g.block_map);
                     _loc1_++;
                  }
               }
               if(this.rope.length > 1)
               {
                  _loc7_ = this.rope_end.dx * this.rope[this.rope.length - 2].unwrap_x + this.rope_end.dy * this.rope[this.rope.length - 2].unwrap_y;
                  if(_loc7_ > 0)
                  {
                     _loc8_ = this.rope[this.rope.length - 2].len + this.rope_end.len;
                     this.rope.pop();
                     this.rope_end = this.rope[this.rope.length - 1];
                     this.rope_end.b = this;
                  }
               }
            }
         }
         if(this.extend_rope_off_count > 0)
         {
            --this.extend_rope_off_count;
         }
         if(this.firing_state == 0 && this.state == SWINGING)
         {
            this.rope_end = null;
            this.rope = new Array();
            this.anchor = null;
            this.state = JUMPING;
            this.falling = true;
         }
         this.g.rope_holder.graphics.clear();
         this.g.rope_holder.graphics.lineStyle(2,1976903,this.rope_alpha);
         if(this.rope_alpha < 1)
         {
            this.rope_alpha += ROPE_ALPHA_FADE;
         }
         if(this.rope.length > 0)
         {
            this.i = 0;
            while(this.i < this.rope.length - 1)
            {
               this.g.rope_holder.graphics.moveTo(this.rope[this.i].a.x,this.rope[this.i].a.y);
               this.g.rope_holder.graphics.lineTo(this.rope[this.i].b.x,this.rope[this.i].b.y);
               ++this.i;
            }
            this.g.rope_holder.graphics.moveTo(this.rope[this.rope.length - 1].a.x,this.rope[this.rope.length - 1].a.y);
            this.g.rope_holder.graphics.lineTo(this.arm_pos.x + this.mc.x,this.arm_pos.y + this.mc.y);
         }
         else if(this.anchor != null && this.anchor.active && this.anchor.rope != null)
         {
            this.g.rope_holder.graphics.moveTo(this.arm_pos.x + this.mc.x,this.arm_pos.y + this.mc.y);
            this.g.rope_holder.graphics.lineTo(this.anchor.mc.x,this.anchor.mc.y);
         }
      }
      
      public function checkHit() : void
      {
         if(!this.active)
         {
            return;
         }
         if(this.ouch)
         {
            ++this.ouch_count;
            if(this.health.value > 0 && this.ouch_count >= OUCH_DELAY)
            {
               this.ouch = false;
               this.hurt = true;
            }
            else if(this.ouch_count >= OUCH_DEATH_DELAY)
            {
               this.ouch = false;
               this.hurt = true;
            }
         }
         if(this.hurt)
         {
            if(this.health.value <= 0)
            {
               this.death();
            }
            else
            {
               ++this.hurt_count;
               this.mc.visible = !this.mc.visible;
               if(this.hurt_count >= HURT_DELAY)
               {
                  this.hurt = false;
                  this.mc.visible = true;
               }
            }
         }
      }
      
      public function sideOf(param1:Number) : int
      {
         param1 += 180;
         if(param1 < 22.5 || param1 >= 337.5)
         {
            return RIGHT;
         }
         if(param1 >= 22.5 && param1 < 67.5)
         {
            return RIGHT;
         }
         if(param1 >= 67.5 && param1 < 112.5)
         {
            return RIGHT;
         }
         if(param1 >= 112.5 && param1 < 157.5)
         {
            return LEFT;
         }
         if(param1 >= 157.5 && param1 < 202.5)
         {
            return LEFT;
         }
         if(param1 >= 202.5 && param1 < 247.5)
         {
            return LEFT;
         }
         if(param1 >= 247.5 && param1 < 292.5)
         {
            return RIGHT;
         }
         if(param1 >= 292.5 && param1 < 337.5)
         {
            return RIGHT;
         }
         return 0;
      }
      
      public function hit() : void
      {
         if(this.ouch || this.hurt || !this.active || this.g.god_mode)
         {
            return;
         }
         NitromeGame.sound_manager.playSound("electric");
         NitromeGame.bonus.dodger.value = 0;
         this.ouch = true;
         this.g.mouse_pressed = false;
         this.ouch_count = 0;
         this.hurt_count = 0;
         if(this.state == STEALTH)
         {
            this.state = RUNNING;
         }
         --this.health.value;
         NitromeGame.timeline.health_panel.gotoAndStop("_" + this.health.value);
      }
      
      public function main() : void
      {
         var _loc1_:int = 0;
         var _loc2_:int = 0;
         var _loc3_:MovieClip = null;
         this.collisions = 0;
         if(this.platform != null)
         {
            this.collisions |= Rect.DOWN;
         }
         if(this.state == RUNNING || this.state == JUMPING || this.state == SWINGING || this.state == STEALTH)
         {
            if(this.state == JUMPING)
            {
               if(py <= y)
               {
                  this.falling = true;
               }
               if(this.falling)
               {
                  this.findFloor();
               }
            }
            if(this.state == RUNNING)
            {
               this.checkFloor();
            }
            this.collision();
            this.updateStars();
            this.checkHit();
            if(!this.active)
            {
               return;
            }
            this.updateAnimState(this.mc);
            this.updateAnimState(this.stealth_mask);
            this.updateMC();
            this.updateArms();
            if(!this.ouch && !this.g.completed)
            {
               this.checkKeys();
            }
            if(this.state != SWINGING)
            {
               if(this.damping_x > DAMPING_X)
               {
                  this.damping_x -= DAMPING_STEP;
               }
               this.verletX(GRAVITY_X,this.damping_x);
            }
            else
            {
               this.verletX(GRAVITY_X,this.damping_x);
            }
            if(this.platform == null)
            {
               if(this.wallslide_count)
               {
                  --this.wallslide_count;
                  if(y + 20 > this.wallslide_block.y + this.wallslide_block.height)
                  {
                     if(Boolean(this.wallslide_block.stacked & DOWN) && this.wallslide_block.y + this.wallslide_block.height < this.map_rect.height)
                     {
                        _loc1_ = this.wallslide_block.x * SCALE >> 0;
                        _loc2_ = this.wallslide_block.y * SCALE >> 0;
                        this.wallslide_block = this.g.block_map[_loc2_ + 1][_loc1_].b;
                     }
                     else
                     {
                        this.wallslide_block = null;
                        this.wallslide_count = 0;
                     }
                  }
                  if(this.wallslide_count > WALLSLIDE_DELAY - 2)
                  {
                     this.verletY(GRAVITY_Y,FORCED_WALLSLIDE_DAMPING_Y);
                  }
                  else
                  {
                     this.verletY(GRAVITY_Y,WALLSLIDE_DAMPING_Y);
                  }
               }
               else
               {
                  this.verletY(GRAVITY_Y,DAMPING_Y);
               }
            }
            this.updateRope();
            this.updateCollisionRect();
            if(this.state == RUNNING && this.level_completed)
            {
               this.active = false;
               _loc3_ = new LevelCompleteMC();
               _loc3_.x = this.mc.x;
               _loc3_.y = this.mc.y;
               this.g.player_holder.addChild(_loc3_);
               this.tidyUp();
            }
         }
      }
      
      public function verletY(param1:Number, param2:Number) : void
      {
         temp_y = y;
         y += param2 * (y - py) + param1;
         py = temp_y;
      }
      
      public function verletX(param1:Number, param2:Number) : void
      {
         temp_x = x;
         x += param2 * (x - px) + param1;
         px = temp_x;
      }
      
      public function findFloor() : void
      {
         this.map_x = (x - (width >> 1)) * SCALE >> 0;
         this.map_y = (y - (height >> 1)) * SCALE >> 0;
         if(this.map_y >= this.g.scroller.height - 1)
         {
            this.map_y = this.g.scroller.height - 2;
         }
         this.collision_array[0] = this.g.block_map[this.map_y][this.map_x];
         this.collision_array[1] = this.g.block_map[this.map_y][this.map_x + 1];
         this.collision_array[2] = this.g.block_map[this.map_y + 1][this.map_x];
         this.collision_array[3] = this.g.block_map[this.map_y + 1][this.map_x + 1];
         this.i = 0;
         while(this.i < this.collision_array.length)
         {
            if(isNaN(this.collision_array[this.i]) && this.collision_array[this.i] != null && Boolean(this.collision_array[this.i].block))
            {
               this.block = this.collision_array[this.i].b;
               if(!(this.block.stacked & Rect.UP))
               {
                  if(!(this.block.x > -1 + x + (width >> 1) || this.block.x + scale - 1 < x - (width >> 1)))
                  {
                     if(!(y + (height >> 1) < this.block.y || y + (height >> 1) > this.block.y + FLOOR_DEPTH + (y - py)))
                     {
                        this.platform = this.block;
                        y = this.block.y - (height >> 1);
                        this.updateCollisionRect();
                        this.state = RUNNING;
                        this.damping_x = DAMPING_X;
                        this.falling = false;
                        this.walljump_left = false;
                        this.walljump_right = false;
                        return;
                     }
                  }
               }
            }
            ++this.i;
         }
      }
      
      public function updateCollisionRect() : void
      {
         this.collision_rect.x = x - (width >> 1);
         this.collision_rect.y = y - (height >> 1);
         this.collision_rect.width = width;
         this.collision_rect.height = height;
      }
      
      public function checkFloor() : void
      {
         if(this.platform != null)
         {
            if(this.platform.x + this.platform.width - 1 < x - (width >> 1) || this.platform.x > -1 + x + (width >> 1) || this.platform.force_field && !this.platform.active)
            {
               this.platform = null;
               this.findFloor();
               if(this.platform == null)
               {
                  this.state = JUMPING;
                  this.falling = true;
                  py = y;
               }
            }
         }
      }
      
      public function scrolling() : void
      {
         this.scroll_target_x = Math.min(0,this.scroll_target_x);
         this.scroll_target_y = Math.min(0,this.scroll_target_y);
         this.scroll_target_x = Math.max(-this.g.scroller.width * scale + this.g.width,this.scroll_target_x);
         this.scroll_target_y = Math.max(-this.g.scroller.height * scale + this.g.height,this.scroll_target_y);
         this.last_canvas_x = this.g.canvas.x;
         this.last_canvas_y = this.g.canvas.y;
         this.g.canvas.x += Math.round((this.scroll_target_x - this.g.canvas.x) * 0.2);
         this.g.canvas.y += Math.round((this.scroll_target_y - this.g.canvas.y) * 0.2);
         if(Key.isDown(Keyboard.LEFT) || Key.isDown(65) || (Key.isDown(Keyboard.RIGHT) || Key.isDown(68)))
         {
            this.virtual_canvas_x += this.g.canvas.x - this.last_canvas_x;
         }
         this.g.back.buildings_1.x = this.virtual_canvas_x * 0.05 >> 0;
         this.g.back.buildings_2.x = this.virtual_canvas_x * 0.1 >> 0;
         if(this.g.back.buildings_1.x > 0)
         {
            this.g.back.buildings_1.x -= 550;
         }
         if(this.g.back.buildings_1.x < -550)
         {
            this.g.back.buildings_1.x += 550;
         }
         if(this.g.back.buildings_2.x > 0)
         {
            this.g.back.buildings_2.x -= 550;
         }
         if(this.g.back.buildings_2.x < -550)
         {
            this.g.back.buildings_2.x += 550;
         }
      }
   }
}

