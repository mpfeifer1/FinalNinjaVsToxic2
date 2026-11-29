package com.nitrome.engine_specific
{
   import com.nitrome.engine.Dot;
   import com.nitrome.engine.Encounter;
   import com.nitrome.engine.Line;
   import com.nitrome.engine.Rect;
   import com.nitrome.engine.Util;
   import flash.display.MovieClip;
   import flash.display.Sprite;
   
   public class SniperSight extends Encounter
   {
      
      public static const SPEED:int = 7;
      
      public static const SIGHT_STEP:int = 5;
      
      public var player:Player;
      
      public var target_line:Line;
      
      public var sight_count:int;
      
      public var targeting:Boolean;
      
      private var fade:Boolean;
      
      public function SniperSight(param1:Sprite, param2:Game)
      {
         super(param1,param2,true);
         has_main = true;
         this.targeting = false;
         if(param2.player != null)
         {
            this.target_line = new Line(new Dot(param1.x,param1.y),param2.player);
         }
      }
      
      public function move() : void
      {
         this.target_line.a.x = mc.x;
         this.target_line.a.y = mc.y;
         if(g.player.state != Player.STEALTH || !Util.onScreen(mc.x,mc.y,g,10))
         {
            this.target_line.updateLine();
         }
         if(this.target_line.len > 10)
         {
            mc.x += this.target_line.dx * SPEED;
            mc.y += this.target_line.dy * SPEED;
         }
      }
      
      override public function resolvePlayerCollision(param1:Player) : void
      {
         var _loc2_:MovieClip = null;
         if(param1.state == Player.STEALTH)
         {
            return;
         }
         if(this.sight_count < SIGHT_STEP * 4)
         {
            ++this.sight_count;
            this.targeting = true;
            if(this.sight_count < SIGHT_STEP)
            {
               (mc as MovieClip).gotoAndStop(2);
            }
            else if(this.sight_count == SIGHT_STEP)
            {
               (mc as MovieClip).gotoAndStop(3);
            }
            else if(this.sight_count == SIGHT_STEP * 2)
            {
               (mc as MovieClip).gotoAndStop(4);
            }
            else if(this.sight_count == SIGHT_STEP * 3)
            {
               (mc as MovieClip).gotoAndStop(5);
            }
         }
         else
         {
            param1.hit();
            this.sight_count = 0;
            (mc as MovieClip).gotoAndStop(1);
            _loc2_ = new BangBigMC();
            _loc2_.x = mc.x;
            _loc2_.y = mc.y;
            g.explosion_holder.addChild(_loc2_);
         }
      }
      
      override public function intersects(param1:Rect) : Boolean
      {
         return param1.intersectsCircle(mc.x,mc.y,20);
      }
      
      public function main() : void
      {
         if(this.fade)
         {
            if(mc.alpha > 0)
            {
               mc.alpha -= 0.2;
               return;
            }
            active = false;
            return;
         }
         if(!this.targeting)
         {
            this.sight_count = 0;
            (mc as MovieClip).gotoAndStop(1);
         }
         if(this.target_line != null)
         {
            this.move();
         }
         else if(g.player != null)
         {
            this.target_line = new Line(new Dot(mc.x,mc.y),g.player);
         }
         this.targeting = false;
      }
      
      public function kill() : void
      {
         if(this.fade || !active)
         {
            return;
         }
         this.fade = true;
      }
   }
}

