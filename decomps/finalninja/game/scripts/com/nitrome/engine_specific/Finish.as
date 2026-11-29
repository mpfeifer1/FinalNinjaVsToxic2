package com.nitrome.engine_specific
{
   import com.nitrome.engine.Encounter;
   import com.nitrome.engine.Rect;
   import flash.display.MovieClip;
   import flash.display.Sprite;
   
   public class Finish extends Encounter
   {
      
      public var collision_rect:Rect;
      
      public function Finish(param1:Sprite, param2:Game)
      {
         super(param1,param2,false);
         this.collision_rect = new Rect(param1.x + 19,param1.y + 16,24,32);
      }
      
      override public function intersects(param1:Rect) : Boolean
      {
         return this.collision_rect.intersects(param1);
      }
      
      override public function resolvePlayerCollision(param1:Player) : void
      {
         g.player.levelComplete();
         this.kill();
      }
      
      public function kill() : void
      {
         if(!active)
         {
            return;
         }
         var _loc1_:MovieClip = new FinishFadeMC();
         NitromeGame.sound_manager.playSound("yatta");
         _loc1_.x = mc.x;
         _loc1_.y = mc.y;
         g.star_holder.addChild(_loc1_);
         g.scroller.map_array_layers[layer][map_y][map_x] = 0;
         active = false;
         g.mouse_pressed = false;
         g.levelComplete();
      }
   }
}

