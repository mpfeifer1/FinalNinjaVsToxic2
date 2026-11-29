package com.nitrome.engine_specific
{
   import flash.display.MovieClip;
   import flash.display.Sprite;
   
   public class EasterEgg extends Coin
   {
      
      public function EasterEgg(param1:Sprite, param2:Game)
      {
         super(param1,param2);
      }
      
      override public function kill() : void
      {
         if(!active)
         {
            return;
         }
         var _loc1_:MovieClip = new CoinFadeMC();
         NitromeGame.sound_manager.playSound("coins");
         --NitromeGame.bonus.egg_count.value;
         _loc1_.x = mc.x;
         _loc1_.y = mc.y;
         g.star_holder.addChild(_loc1_);
         g.scroller.map_array_layers[layer][map_y][map_x] = 0;
         active = false;
      }
   }
}

